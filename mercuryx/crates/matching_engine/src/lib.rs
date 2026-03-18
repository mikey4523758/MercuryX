pub mod order;
pub mod trade;
pub mod order_book;
pub mod matching;
pub mod engine;

use serde::{Serialize, Deserialize};
use uuid::Uuid;

pub use crate::order::{Order, OrderSide};
pub use crate::trade::Trade;

/// Represents different types of market events that can occur.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketEvent {
    /// An order was submitted to the matching engine.
    OrderSubmitted(Order),
    /// An order was cancelled, including its ID, price, and side.
    OrderCancelled {
        order_id: Uuid,
        price: u64,
        side: OrderSide,
    },
    /// A trade was executed between two orders.
    TradeExecuted(Trade),
}

#[cfg(test)]
mod tests {
    use super::engine::MatchingEngine;
    use super::order::{Order, OrderSide, OrderType};
    use uuid::Uuid;
    use log::info;

    fn init_logger() {
        let _ = env_logger::builder().is_test(true).try_init();
    }

    #[test]
    fn test_basic_limit_match() {
        init_logger();
        info!("Starting test_basic_limit_match");
        let mut engine = MatchingEngine::new();
        let trader_a = Uuid::new_v4();
        let trader_b = Uuid::new_v4();

        // Sell 10 units at 100
        let sell_order = Order::new(trader_a, 100, 10, OrderSide::Sell, OrderType::Limit);
        engine.submit_order(sell_order);

        // Buy 5 units at 100
        let buy_order = Order::new(trader_b, 100, 5, OrderSide::Buy, OrderType::Limit);
        let trades = engine.submit_order(buy_order);

        assert_eq!(trades.len(), 1);
        assert_eq!(trades[0].quantity, 5);
        assert_eq!(trades[0].price, 100);
    }
}