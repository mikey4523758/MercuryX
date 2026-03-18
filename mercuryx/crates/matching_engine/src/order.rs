use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    New,
    PartiallyFilled,
    Filled,
    Cancelled,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub trader_id: Uuid,
    pub price: u64,        // Represented in cents/pips to avoid floating point issues
    pub quantity: u64,
    pub remaining_quantity: u64,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub status: OrderStatus,
    pub timestamp: DateTime<Utc>,
}

impl Order {
    pub fn new(
        trader_id: Uuid,
        price: u64,
        quantity: u64,
        side: OrderSide,
        order_type: OrderType,
    ) -> Self {
        assert!(price > 0, "Order price must be greater than zero");
        assert!(quantity > 0, "Order quantity must be greater than zero");

        Self {
            id: Uuid::new_v4(),
            trader_id,
            price,
            quantity,
            remaining_quantity: quantity,
            side,
            order_type,
            status: OrderStatus::New,
            timestamp: Utc::now(),
        }
    }

    pub fn is_filled(&self) -> bool {
        self.remaining_quantity == 0
    }
}