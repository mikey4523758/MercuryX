use matching_engine::order::{OrderSide, OrderType};
use crate::load_generator::OrderRequest;
use rand::Rng;
use uuid::Uuid;
use log::info;

pub struct TraderBot {
    pub id: Uuid,
    pub risk_tolerance: f64, // 0.0 to 1.0
}

impl TraderBot {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            risk_tolerance: rand::thread_rng().gen_range(0.1..0.9),
        }
    }

    /// Generates a random order based on current "market feel"
    pub fn generate_order(&self, last_price: u64) -> OrderRequest {
        let mut rng = rand::thread_rng();
        
        // Randomly choose side
        let side = if rng.gen_bool(0.5) { OrderSide::Buy } else { OrderSide::Sell };
        
        // Price volatility: +/- 5% of last price
        let price_offset = (last_price as f64 * 0.05 * rng.gen_range(-1.0..1.0)) as i64;
        let price = (last_price as i64 + price_offset).max(1) as u64;

        // Quantity influenced by risk tolerance
        let max_quantity = (100.0 * self.risk_tolerance) as u64;
        let quantity = rng.gen_range(1..=max_quantity.max(1));

        // 80% Limit orders, 20% Market orders for variety
        let order_type = if rng.gen_bool(0.8) {
            OrderType::Limit
        } else {
            OrderType::Market
        };

        let order = OrderRequest {
            trader_id: self.id,
            price,
            quantity,
            side,
            order_type,
        };

        info!("TraderBot {} generated order: {:?}", self.id, order);
        order
    }
}