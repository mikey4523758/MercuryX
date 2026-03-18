use axum::{
    async_trait,
    extract::{FromRequest, RequestParts},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    middleware::Next,
};
use uuid::Uuid;
use std::sync::Arc;

#[derive(Clone)]
pub struct AuthContext {
    pub trader_id: Uuid,
}

// Middleware to validate API Key / JWT
pub async fn auth_middleware<B>(
    mut req: RequestParts<B>,
    next: Next<B>,
) -> impl IntoResponse {
    match extract_and_validate_token(req.headers()).await {
        Ok(trader_id) => {
            req.extensions_mut().insert(AuthContext { trader_id });
            next.run(req).await
        }
        Err(err) => err.into_response(),
    }
}

// Extract and validate the token from headers
async fn extract_and_validate_token(headers: &HeaderMap) -> Result<Uuid, (StatusCode, &'static str)> {
    if let Some(auth_value) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_value.to_str() {
            if let Some(trader_id) = validate_token(auth_str).await {
                return Ok(trader_id);
            }
        }
    }
    Err((StatusCode::UNAUTHORIZED, "Invalid or missing Authorization token"))
}

// Replace this mock function with real token validation logic
async fn validate_token(token: &str) -> Option<Uuid> {
    // Example: Decode JWT or validate API key
    // Ensure proper error handling and security checks
    if token == "valid_token" {
        Some(Uuid::new_v4()) // Replace with actual trader_id extraction logic
    } else {
        None
    }
}

// Implement FromRequest for AuthContext
#[async_trait]
impl<B> FromRequest<B> for AuthContext
where
    B: Send,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request(req: RequestParts<B>) -> Result<Self, Self::Rejection> {
        req.extensions()
            .get::<AuthContext>()
            .cloned()
            .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized"))
    }
}