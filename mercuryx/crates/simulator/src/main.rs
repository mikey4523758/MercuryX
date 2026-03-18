mod trader_bot;
mod load_generator;

use log::info;

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("Starting simulator...");

    let generator = load_generator::LoadGenerator::new("http://localhost:3000", 50);
    // Aim for 1000 orders per second
    generator.run(1000).await;
}