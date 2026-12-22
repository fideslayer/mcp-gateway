use crate::gateway_request_trace::GatewayRequestSpan;
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// The request trace id for logs and messages. Without a valid one, a random 32-hex code.
pub(super) fn request_trace_code(parts: &Parts) -> String {
    parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map_or_else(
            || format!("{:032x}", rand::random::<u128>()),
            |id| id.to_string(),
        )
}
