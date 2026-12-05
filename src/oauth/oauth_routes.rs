use std::sync::Arc;

use axum::{Router, routing::get};
use http::{Method, header::CONTENT_TYPE};
use tower_http::cors::{Any, CorsLayer};

use super::authorization_server_metadata::authorization_server_metadata;
use crate::mcp::AppState;

/// Browser clients (MCP Inspector) call these routes from another origin.
pub fn oauth_routes() -> Router<Arc<AppState>> {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE]);
    Router::new()
        .route(
            "/.well-known/oauth-authorization-server",
            get(authorization_server_metadata),
        )
        .layer(cors)
}
