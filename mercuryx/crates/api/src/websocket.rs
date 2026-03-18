use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    response::IntoResponse,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use crate::AppState;
use std::sync::Arc;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut _receiver) = socket.split();
    let mut rx = state.market_broadcast.subscribe();

    while let Ok(event) = rx.recv().await {
        match serde_json::to_string(&event) {
            Ok(msg) => {
                if sender.send(Message::Text(msg)).await.is_err() {
                    break; // Client disconnected
                }
            }
            Err(e) => {
                tracing::error!("Failed to serialize WebSocket message: {}", e);
                break;
            }
        }
    }
    tracing::info!("WebSocket connection closed");
}