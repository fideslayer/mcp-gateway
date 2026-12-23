//! The FidesLayer mark, served from this host so that MCP clients do not show
//! an older icon cached for the parent domain.

use std::sync::Arc;

use axum::{Router, http::header::CONTENT_TYPE, response::Html, routing::get};

use crate::{mcp::AppState, method_not_allowed::get_only};

#[cfg(test)]
mod tests;

/// The mark as a `data:` URI, so `serverInfo.icons` needs no public base URL.
pub(crate) const ICON_DATA_URI: &str = include_str!("assets/icon_data_uri.txt");

pub(crate) fn brand_icon_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("index.html")) }).fallback(get_only),
        )
        .route(
            "/favicon.ico",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/x-icon")],
                    include_bytes!("assets/favicon.ico").as_slice(),
                )
            })
            .fallback(get_only),
        )
        .route(
            "/favicon.svg",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/svg+xml")],
                    include_str!("assets/favicon.svg"),
                )
            })
            .fallback(get_only),
        )
        .route(
            "/apple-touch-icon.png",
            get(|| async {
                (
                    [(CONTENT_TYPE, "image/png")],
                    include_bytes!("assets/apple-touch-icon.png").as_slice(),
                )
            })
            .fallback(get_only),
        )
}
