use axum::{
    extract::State, 
    Json, 
    response::IntoResponse, // Added this import
    http::StatusCode
};
use crate::{AppState, EngineCommand};
// Since matching_engine is a separate crate, we don't use 'crate::' prefix
use matching_engine::order::{Order, OrderSide, OrderType}; 
use std::sync::Arc;
use uuid::Uuid;

#[derive(serde::Deserialize)]
pub struct OrderRequest {
    pub trader_id: Uuid,
    pub price: u64,
    pub quantity: u64,
    // Fix: Removed 'crate::matching_engine' and used the imported types directly
    pub side: OrderSide, 
    pub order_type: OrderType,
}

pub async fn place_order(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<OrderRequest>,
) -> impl IntoResponse {
    // 1. Convert the Request into a full internal Order
    let order = Order::new(
        payload.trader_id,
        payload.price,
        payload.quantity,
        payload.side,
        payload.order_type,
    );

    let order_id = order.id;

    // 2. Offload the order to the Engine's processing queue
    if let Err(e) = state.tx.send(EngineCommand::SubmitOrder(order)).await {
        tracing::error!("Failed to queue order {}: {}", order_id, e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR, 
            Json(serde_json::json!({"error": "Engine unavailable"}))
        ).into_response();
    }

    tracing::info!("Order {} successfully queued for trader {}", order_id, payload.trader_id);

    // 3. Return the Order ID
    (StatusCode::ACCEPTED, Json(order_id)).into_response()
}

pub async fn get_orderbook(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let engine = state.engine.lock().await;
    tracing::info!("Order book retrieved");
    Json(serde_json::json!({
        "bids": engine.order_book.bids,
        "asks": engine.order_book.asks
    }))
}