use std::sync::Arc;
use tokio::sync::{mpsc, broadcast, Mutex};
use tokio::time::{interval, Duration};
use axum::{routing::{get, post}, Router};
use matching_engine::engine::MatchingEngine;
use persistence::db::Database;
use persistence::snapshots::SnapshotManager;
use matching_engine::MarketEvent; 
use tracing::{info, error};
use dotenv::dotenv;
use tokio::signal;
use config::Config;
use tower_http::cors::{Any, CorsLayer};

mod rest;
mod websocket;

pub enum EngineCommand {
    SubmitOrder(matching_engine::order::Order),
    CancelOrder(uuid::Uuid, u64, matching_engine::order::OrderSide),
}

pub struct AppState {
    pub tx: mpsc::Sender<EngineCommand>,
    pub market_broadcast: broadcast::Sender<MarketEvent>,
    pub engine: Arc<Mutex<MatchingEngine>>,
}

async fn health_check() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenv().ok();

    // Initialize logging
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = Config::builder()
        .add_source(config::File::with_name("config/default").required(false))
        .add_source(config::Environment::with_prefix("MERCURY")) 
        .build()
        .unwrap(); 

    let db_url: String = config.get("DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("DATABASE_URL must be set");
    
    let snapshot_interval: u64 = config.get("SNAPSHOT_INTERVAL").unwrap_or(300);
    if snapshot_interval == 0 {
        panic!("SNAPSHOT_INTERVAL must be greater than 0");
    }
    
    let server_addr: String = config.get("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());

    // 1. Initialize Persistence & Snapshot Manager
    let db = Database::new(&db_url).await.map_err(|e| {
        error!("Failed to connect to database: {}", e);
        e
    })?;
    let sm = SnapshotManager::new("./snapshots");

    // 2. Recovery
    let engine = match sm.load_latest()? {
        Some((mut loaded_engine, last_id)) => {
            info!("Snapshot found at event {}. Hydrating...", last_id);
            db.hydrate_engine(&mut loaded_engine, last_id).await?;
            loaded_engine
        }
        None => {
            info!("No snapshot found. Starting fresh engine.");
            MatchingEngine::new()
        }
    };

    let engine_handle = Arc::new(Mutex::new(engine));
    let (cmd_tx, mut cmd_rx) = mpsc::channel(10000);
    let (event_tx, _) = broadcast::channel(1000);

    // 3. Matching Engine Thread
    let engine_for_thread = engine_handle.clone();
    let event_tx_for_thread = event_tx.clone();
    tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            let mut engine = engine_for_thread.lock().await;
            match cmd {
                EngineCommand::SubmitOrder(order) => {
                    if let Ok(trades) = engine.submit_order(order) {
                        for trade in trades {
                            let _ = event_tx_for_thread.send(MarketEvent::TradeExecuted(trade));
                        }
                    }
                }
                EngineCommand::CancelOrder(id, price, side) => {
                    let _ = engine.cancel_order(id, price, side);
                }
            }
        }
    });

    // 4. Background Snapshot Worker
    let engine_for_snapshot = engine_handle.clone();
    let sm_for_worker = sm.clone();
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(snapshot_interval));
        loop {
            ticker.tick().await;
            let (clone, id) = {
                let e = engine_for_snapshot.lock().await;
                ((*e).clone(), e.last_event_id)
            };
            let sm_clone = sm_for_worker.clone();
            let _ = tokio::task::spawn_blocking(move || {
                let _ = sm_clone.save_snapshot(&clone, id);
            }).await;
        }
    });

    // 5. Setup State and CORS
    let state = Arc::new(AppState {
        tx: cmd_tx.clone(),
        market_broadcast: event_tx.clone(),
        engine: engine_handle,
    });

    // CORS configuration - allowing the frontend origin
    let cors = CorsLayer::new()
        .allow_origin(Any) 
        .allow_methods(Any)
        .allow_headers(Any);

    // 6. Build Router with CORS Layer
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/order", post(rest::place_order))
        .route("/ws/market", get(websocket::ws_handler))
        .route("/orderbook", get(rest::get_orderbook))
        .with_state(state)
        .layer(cors); // Applying the CORS layer to the entire app

    info!("Starting server on {}", server_addr);

    let listener = tokio::net::TcpListener::bind(&server_addr).await.map_err(|e| {
        error!("Failed to bind server: {}", e);
        e
    })?;

    let server = axum::serve(listener, app);
    
    tokio::select! {
        result = server => {
            if let Err(e) = result {
                error!("Server error: {}", e);
            }
        }
        _ = signal::ctrl_c() => {
            info!("Shutdown signal received. Stopping server...");
        }
    }

    Ok(())
}