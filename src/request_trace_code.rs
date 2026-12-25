//! The trace code of an inbound request: the trace id its tool error replies and logs carry.

use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Map, Value};
use tracing::warn;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

/// The code a tool call's reply carries, kept on its request for the cause logs.
#[derive(Clone)]
pub(crate) struct ReplyTraceCode(pub(crate) String);

/// Returns the reply's code if one is set, else the request's trace id, or `None`
/// when no trace is active for the request.
pub(crate) fn request_trace_code(extensions: &http::Extensions) -> Option<String> {
    if let Some(ReplyTraceCode(code)) = extensions.get() {
        return Some(code.clone());
    }
    extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string())
}

/// The given trace code, or a random one so the log line can still be found.
pub(crate) fn trace_code_or_random(trace_code: Option<String>) -> String {
    trace_code.unwrap_or_else(|| TraceId::from(rand::random::<u128>()).to_string())
}

/// The trace code of the request being handled, for code with no access to it.
pub(crate) fn current_trace_code() -> String {
    let id = tracing::Span::current()
        .context()
        .span()
        .span_context()
        .trace_id();
    trace_code_or_random((id != TraceId::INVALID).then(|| id.to_string()))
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

#[cfg(test)]
#[path = "request_trace_code_tests.rs"]
mod request_trace_code_tests;
