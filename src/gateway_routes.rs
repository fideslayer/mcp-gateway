use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    brand_icon::brand_icon_routes,
    mcp::{AppState, health, protected_resource_metadata},
    oauth,
};

pub(crate) fn gateway_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource_metadata),
        )
        .route(
            "/mcp/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .merge(oauth::oauth_routes())
        .merge(brand_icon_routes())
}
