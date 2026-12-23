use std::sync::Arc;

use axum::{
    Json, Router,
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use opentelemetry::trace::{TraceContextExt, TraceId};
use serde_json::json;
use tracing::warn;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::{
    brand_icon::brand_icon_routes,
    gateway_request_trace::GatewayRequestSpan,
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
        // Last, so it covers the merged routes too.
        .method_not_allowed_fallback(method_not_allowed)
}

/// Says what went wrong, with the trace code to report, instead of an empty 405.
async fn method_not_allowed(request: Request) -> Response {
    let trace_code = request
        .extensions()
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string());
    let trace_code = trace_code.as_deref().unwrap_or("-");
    warn!(method = %request.method(), path = %request.uri().path(), %trace_code, "method not allowed");
    let body = json!({
        "error": "method_not_allowed",
        "message": format!(
            "This address does not accept {} requests. Check the request method and try again.",
            request.method()
        ),
        "trace_code": trace_code,
    });
    (StatusCode::METHOD_NOT_ALLOWED, Json(body)).into_response()
}
