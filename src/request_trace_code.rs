//! The trace code of an inbound request: the trace id its log lines and spans carry.

use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

/// Returns the request's trace id, or `None` when no trace is active for the request.
pub(crate) fn request_trace_code(extensions: &http::Extensions) -> Option<String> {
    extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string())
}

/// Appends the trace code to an error text. Without a code the text is unchanged.
pub(crate) fn with_trace_code(text: &str, code: Option<&str>) -> String {
    match code {
        None => text.to_owned(),
        Some(code) if text.is_empty() => format!("trace code {code}"),
        Some(code) => format!("{text}; trace code {code}"),
    }
}
