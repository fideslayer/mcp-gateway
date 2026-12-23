use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    brand_icon::brand_icon_routes,
    mcp::{AppState, health, protected_resource_metadata},
    method_not_allowed::get_only,
    oauth,
};

pub(crate) fn gateway_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health).fallback(get_only))
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource_metadata).fallback(get_only),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource_metadata).fallback(get_only),
        )
        .route(
            "/mcp/.well-known/oauth-protected-resource",
            get(protected_resource_metadata).fallback(get_only),
        )
        .merge(oauth::oauth_routes())
        .merge(brand_icon_routes())
}
