use crate::order::{Order, OrderSide};
use crate::order_book::OrderBook;
use crate::trade::Trade;
use crate::matching::{match_order};
use crate::MarketEvent;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;
use log::{info, warn};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MatchingEngine {
    pub order_book: OrderBook,
    pub trade_history: VecDeque<Trade>,
    pub last_event_id: i64,      // Tracks the last persisted event for recovery
    pub last_price: u64,         // Current market price
    pub is_halted: bool,         // Circuit Breaker state
    max_history: usize,
}

impl MatchingEngine {
    pub fn new() -> Self {
        Self {
            order_book: OrderBook::new(),
            trade_history: VecDeque::with_capacity(1000),
            last_event_id: 0,
            last_price: 0,
            is_halted: false,
            max_history: 1000,
        }
    }

    /// Primary entry point for order submission
    pub fn submit_order(&mut self, order: Order) -> Result<Vec<Trade>, String> {
        info!("Submitting order: {:?}", order);
        if self.is_halted {
            warn!("Order submission rejected: trading is halted");
            return Err("Trading is currently halted by circuit breaker".to_string());
        }

        // 1. Run the matching algorithm
        let result = match_order(order, &mut self.order_book);
        
        // 2. If it's a Limit Order with remaining quantity, rest it in the book
        if let Some(remaining) = result.remaining_order {
            self.order_book.insert(remaining);
        }

        // 3. Update the ticker price based on the last executed trade
        if let Some(last_trade) = result.trades.last() {
            self.check_volatility_circuit_breaker(last_trade.price);
            self.last_price = last_trade.price;
        }

        // 4. Update internal history
        self.record_trades(&result.trades);

        Ok(result.trades)
    }

    pub fn process_event(&mut self, event: MarketEvent) {
        match event {
            MarketEvent::OrderSubmitted(order) => {
                // We don't care about the return Vec<Trade> during hydration 
                // because the trades are already saved as their own events!
                let _ = self.submit_order(order);
            }
            MarketEvent::OrderCancelled { order_id, price, side } => {
                let _ = self.cancel_order(order_id, price, side);
            }
            MarketEvent::TradeExecuted(trade) => {
                // During hydration, we just update the price/history 
                // to match what happened in the past
                self.last_price = trade.price;
                self.record_trades(&[trade]);
            }
        }
    }

    /// Logic to halt the exchange if price moves too fast (e.g., >10% move)
    fn check_volatility_circuit_breaker(&mut self, new_price: u64) {
        info!("Checking circuit breaker for new price: {}", new_price);
        if self.last_price == 0 { return; }
        
        let price_diff = if new_price > self.last_price {
            new_price - self.last_price
        } else {
            self.last_price - new_price
        };

        // If price moves more than 10% in a single trade sequence, halt
        if price_diff > (self.last_price / 10) {
            self.is_halted = true;
            // In production, this would trigger an alert to the admin console
        }
    }

    pub fn cancel_order(&mut self, order_id: Uuid, price: u64, side: OrderSide) -> bool {
        info!("Canceling order: id={:?}, price={}, side={:?}", order_id, price, side);
        if self.is_halted { return false; }
        self.order_book.cancel_order(order_id, price, side).is_some()
    }

    fn record_trades(&mut self, trades: &[Trade]) {
        for trade in trades {
            if self.trade_history.len() >= self.max_history {
                self.trade_history.pop_front();
            }
            self.trade_history.push_back(trade.clone());
        }
    }

    /// Used during recovery to jump the engine to the correct event ID
    pub fn set_last_event_id(&mut self, id: i64) {
        self.last_event_id = id;
    }

    pub fn resume_trading(&mut self) {
        self.is_halted = false;
    }
}