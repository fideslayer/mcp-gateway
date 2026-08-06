mod responses;
mod tools;
mod types;
mod upstream;

pub use tools::McpGateway;
pub use upstream::AppState;

use std::sync::Arc;

use axum::{Json, extract::State, response::IntoResponse};
use serde_json::json;

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "fideslayer-mcp-gateway" }))
}

pub async fn protected_resource_metadata(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(json!({
        "resource": state.config.resource_uri,
        "authorization_servers": [state.config.jwt_issuer],
        "scopes_supported": [state.config.required_scope],
    }))
}
