use axum::{
    Json,
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use opentelemetry::trace::{TraceContextExt, TraceId};
use serde_json::json;
use tracing::warn;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

/// Says what went wrong, with the trace code to report, instead of an empty 405.
pub(super) async fn method_not_allowed(request: Request) -> Response {
    let trace_code = request
        .extensions()
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string());
    warn!(
        method = %request.method(),
        path = %request.uri().path(),
        trace_code = %trace_code.as_deref().unwrap_or("-"),
        "method not allowed"
    );
    let mut message = String::from("This address accepts only GET and HEAD requests.");
    let mut body = json!({ "error": "method_not_allowed" });
    if let Some(trace_code) = trace_code {
        message.push_str(" If this keeps happening, report the trace code.");
        body["trace_code"] = trace_code.into();
    }
    body["message"] = message.into();
    (StatusCode::METHOD_NOT_ALLOWED, Json(body)).into_response()
}
