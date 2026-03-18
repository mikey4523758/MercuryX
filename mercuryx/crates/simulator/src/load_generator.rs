use crate::trader_bot::TraderBot;
use serde::Serialize;
use matching_engine::order::{OrderSide, OrderType};
use uuid::Uuid;
use std::time::Duration;
use tokio::time::sleep;
use log::{info, error};

#[derive(Serialize)]
pub struct OrderRequest {
    pub trader_id: Uuid,
    pub price: u64,
    pub quantity: u64,
    pub side: OrderSide,
    pub order_type: OrderType,
}

pub struct LoadGenerator {
    pub api_url: String,
    pub bots: Vec<TraderBot>,
}

impl LoadGenerator {
    pub fn new(api_url: &str, bot_count: usize) -> Self {
        let bots = (0..bot_count).map(|_| TraderBot::new()).collect();
        Self {
            api_url: api_url.to_string(),
            bots,
        }
    }

    pub async fn run(&self, orders_per_second: u64) {
        let client = reqwest::Client::new();
        let interval = Duration::from_micros(1_000_000 / orders_per_second);
        let mut last_known_price = 10000; // Starting at $100.00

        info!("Starting load generator: {} bots, {} ops/sec", self.bots.len(), orders_per_second);

        loop {
            for bot in &self.bots {
                let order = bot.generate_order(last_known_price);
                
                let url = format!("{}/order", self.api_url);
                match client.post(&url)
                    .json(&order)
                    .send()
                    .await
                {
                    Ok(response) => {
                        if response.status().is_success() {
                            info!("Order submitted successfully: {:?}", order);
                        } else {
                            error!("Failed to submit order: {:?}, Status: {}", order, response.status());
                        }
                    }
                    Err(e) => error!("HTTP request error: {}", e),
                }

                sleep(interval).await;
            }
        }
    }
}