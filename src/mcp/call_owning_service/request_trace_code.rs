use crate::gateway_request_trace::GatewayRequestSpan;
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// The request trace id for logs and messages. None without a valid span.
pub(super) fn request_trace_code(parts: &Parts) -> Option<String> {
    parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string())
}
