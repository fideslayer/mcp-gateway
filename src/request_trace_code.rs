//! The trace code of an inbound request: the trace id its tool error replies and logs carry.

use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Map, Value};
use tracing::warn;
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

/// The message and data of an error with a trace code: the text ends in "; trace code X"
/// and `data.trace_id` holds the code. Other keys of `data` are kept.
/// A `data` value that is not an object is replaced, and the replacement is logged.
pub(crate) fn trace_error_fields(
    message: &str,
    data: Option<Value>,
    code: &str,
) -> (String, Value) {
    let mut data = match data {
        Some(Value::Object(data)) => data,
        Some(Value::Null) | None => Map::new(),
        Some(_) => {
            warn!(
                trace_code = %code,
                "error data was not an object and was replaced by the trace code"
            );
            Map::new()
        }
    };
    data.insert("trace_id".into(), code.into());
    (format!("{message}; trace code {code}"), Value::Object(data))
}

/// Appends a "trace code X" text block to a failed tool result. Other results stay unchanged.
pub(crate) fn append_trace_code_block(
    mut result: CallToolResult,
    code: Option<&str>,
) -> CallToolResult {
    if let (Some(code), Some(true)) = (code, result.is_error) {
        result
            .content
            .push(ContentBlock::text(format!("trace code {code}")));
    }
    result
}
