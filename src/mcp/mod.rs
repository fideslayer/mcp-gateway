mod responses;
mod tools;
mod types;
mod upstream;

pub use tools::McpGateway;
pub use upstream::AppState;

use axum::{Json, response::IntoResponse};
use serde_json::json;

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "fideslayer-mcp-gateway" }))
}
