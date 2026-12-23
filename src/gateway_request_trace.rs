//! Inbound request spans, with the response status recorded for trace backends.

use std::time::Duration;

use axum::{
    Router,
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
};
use http::Extensions;
use opentelemetry::global;
use opentelemetry::trace::{TraceContextExt, TraceId};
use opentelemetry_http::HeaderExtractor;
use tower_http::trace::TraceLayer;
use tracing::{Span, debug, field::Empty, info_span};
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// The inbound request span, reachable from MCP handlers that rmcp runs on spawned tasks.
#[derive(Clone)]
pub(crate) struct GatewayRequestSpan(pub(crate) Span);

/// Wraps every route in a request span that records the response status code and
/// exports 5xx responses with OpenTelemetry status Error; 4xx stay Unset.
pub(crate) fn trace_gateway_requests(app: Router) -> Router {
    app.layer(axum::middleware::from_fn(expose_request_span))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(create_gateway_request_trace_span)
                .on_response(record_response_status),
        )
}

/// Marks the request span as Error when the HTTP response stays 200, such as an MCP
/// tool call whose owning service failed with 5xx or could not be reached.
pub(crate) fn mark_request_span_failed(extensions: &Extensions) {
    if let Some(GatewayRequestSpan(span)) = extensions.get::<GatewayRequestSpan>() {
        span.record("otel.status_code", "ERROR");
        span.record("otel.status_description", "Owning service request failed");
    }
}

/// Trace id of the inbound request, or None when no valid trace is active.
pub(crate) fn trace_code(extensions: &Extensions) -> Option<String> {
    let GatewayRequestSpan(span) = extensions.get::<GatewayRequestSpan>()?;
    let id = span.context().span().span_context().trace_id();
    (id != TraceId::INVALID).then(|| id.to_string())
}

/// Builds an inbound server span whose parent is the W3C context sent by the caller.
fn create_gateway_request_trace_span<B>(request: &http::Request<B>) -> Span {
    // Route template, not the concrete path: keeps the attribute low-cardinality.
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str);
    let span = info_span!(
        "request",
        method = %request.method(),
        // Path only: OAuth callbacks carry the authorization code in the query.
        uri = %request.uri().path(),
        http.route = route,
        version = ?request.version(),
        http.response.status_code = Empty,
        otel.status_code = Empty,
        otel.status_description = Empty,
    );
    global::get_text_map_propagator(|propagator| {
        if span
            .set_parent(propagator.extract(&HeaderExtractor(request.headers())))
            .is_err()
        {
            debug!("request span already had an OpenTelemetry parent");
        }
    });
    span
}

fn record_response_status<B>(response: &http::Response<B>, _latency: Duration, span: &Span) {
    let status = response.status();
    span.record("http.response.status_code", i64::from(status.as_u16()));
    if status.is_server_error() {
        span.record("otel.status_code", "ERROR");
        span.record(
            "otel.status_description",
            status.canonical_reason().unwrap_or("Server error"),
        );
    }
}

async fn expose_request_span(mut request: Request, next: Next) -> Response {
    request
        .extensions_mut()
        .insert(GatewayRequestSpan(Span::current()));
    next.run(request).await
}

#[cfg(test)]
#[path = "gateway_request_trace_tests.rs"]
mod gateway_request_trace_tests;
