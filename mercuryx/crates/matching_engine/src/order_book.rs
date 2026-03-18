use std::collections::{BTreeMap, VecDeque};
use crate::order::{Order, OrderSide};
use uuid::Uuid;
use log::info;
use serde::{Serialize, Deserialize}; // Add this import for serialization/deserialization

#[derive(Debug, Serialize, Deserialize, Clone)] // Add these derives
pub struct OrderBook {
    pub bids: BTreeMap<u64, VecDeque<Order>>, // Descending: Key is Price
    pub asks: BTreeMap<u64, VecDeque<Order>>, // Ascending: Key is Price
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, order: Order) {
        info!("Inserting order: {:?}", order);
        let book = match order.side {
            OrderSide::Buy => &mut self.bids,
            OrderSide::Sell => &mut self.asks,
        };

        book.entry(order.price)
            .or_insert_with(VecDeque::new)
            .push_back(order);
    }

    pub fn cancel_order(&mut self, order_id: Uuid, price: u64, side: OrderSide) -> Option<Order> {
        info!("Attempting to cancel order: id={:?}, price={}, side={:?}", order_id, price, side);
        let book = match side {
            OrderSide::Buy => &mut self.bids,
            OrderSide::Sell => &mut self.asks,
        };

        if let Some(orders) = book.get_mut(&price) {
            if let Some(pos) = orders.iter().position(|o| o.id == order_id) {
                let removed = orders.remove(pos);
                // Clean up empty price levels to keep BTreeMap traversals fast
                if orders.is_empty() {
                    book.remove(&price);
                }
                return removed;
            }
        }
        None
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().cloned()
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().cloned()
    }
}