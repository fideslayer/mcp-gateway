use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::ErrorData as McpError;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use super::rejected_request_message::write_advice;
use crate::gateway_request_trace::GatewayRequestSpan;

/// The request trace id, or `None` when no trace span exists.
pub(super) fn trace_code_of(parts: &Parts) -> Option<String> {
    let span = parts.extensions.get::<GatewayRequestSpan>()?;
    let id = span.0.context().span().span_context().trace_id();
    (id != TraceId::INVALID).then(|| id.to_string())
}

/// `Service unavailable`, with the write warning when a change may be applied
/// and the trace code when a trace span exists.
pub(super) fn service_unavailable(parts: &Parts, write: bool) -> McpError {
    let mut text = "Service unavailable.".to_owned();
    if write {
        text = format!("{text} {}", write_advice());
    }
    if let Some(id) = trace_code_of(parts) {
        text = format!("{text} Trace code: {id}.");
    }
    McpError::internal_error(text, None)
}
