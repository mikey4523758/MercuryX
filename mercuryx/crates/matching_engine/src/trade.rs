use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub trade_id: Uuid,
    pub buy_order_id: Uuid,
    pub sell_order_id: Uuid,
    pub price: u64,
    pub quantity: u64,
    pub timestamp: DateTime<Utc>,
}

impl Trade {
    pub fn new(buy_id: Uuid, sell_id: Uuid, price: u64, quantity: u64) -> Self {
        Self {
            trade_id: Uuid::new_v4(),
            buy_order_id: buy_id,
            sell_order_id: sell_id,
            price,
            quantity,
            timestamp: Utc::now(),
        }
    }
}