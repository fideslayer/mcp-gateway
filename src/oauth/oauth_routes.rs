use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use http::{Method, header::CONTENT_TYPE};
use tower_http::cors::{Any, CorsLayer};

use super::{
    approve_redirect::approve, authorization_server_metadata::authorization_server_metadata,
    authorize_redirect::authorize, callback_redirect::callback, register_client::register_client,
    token_proxy::token, token_revoke::revoke,
};
use crate::{
    mcp::AppState,
    method_not_allowed::{get_only, post_only},
};

/// Browser clients (MCP Inspector) call the metadata, register and token routes cross-origin.
/// Top-level navigations (authorize, callback) need no CORS.
pub fn oauth_routes() -> Router<Arc<AppState>> {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE]);
    let browser_routes = Router::new()
        .route(
            "/.well-known/oauth-authorization-server",
            get(authorization_server_metadata).fallback(get_only),
        )
        .route("/register", post(register_client).fallback(post_only))
        .route("/oauth/token", post(token).fallback(post_only))
        .route("/oauth/revoke", post(revoke).fallback(post_only))
        .layer(cors);
    let navigation_routes = Router::new()
        .route("/oauth/authorize", get(authorize).fallback(get_only))
        .route("/oauth/callback", get(callback).fallback(get_only))
        .route("/oauth/approve", get(approve).fallback(get_only));
    browser_routes.merge(navigation_routes)
}
