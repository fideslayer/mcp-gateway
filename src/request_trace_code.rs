//! The trace code of an inbound request: the trace id its log lines, spans and replies carry.

use axum::{extract::Request, http::HeaderValue, middleware::Next, response::Response};
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::{Map, Value};
use tracing::{error, warn};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

/// Response header that carries the trace id of the request.
const TRACE_ID_HEADER: &str = "x-trace-id";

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

/// The message and data of an error with a trace code: the text ends in "; trace code X"
/// and `data.trace_id` holds the code. Other keys of `data` are kept.
/// A `data` value that is not an object is replaced.
pub(crate) fn trace_error_fields(
    message: &str,
    data: Option<Value>,
    code: &str,
) -> (String, Value) {
    let mut data = match data {
        Some(Value::Object(data)) => data,
        _ => Map::new(),
    };
    data.insert("trace_id".into(), code.into());
    (with_trace_code(message, Some(code)), Value::Object(data))
}

/// Appends a "trace code X" text block to a failed tool result. Other results stay unchanged.
pub(crate) fn append_trace_code_block(
    mut result: CallToolResult,
    code: Option<&str>,
) -> CallToolResult {
    if let (Some(code), Some(true)) = (code, result.is_error) {
        result
            .content
            .push(ContentBlock::text(with_trace_code("", Some(code))));
    }
    result
}

/// Sets the `x-trace-id` header of each reply that has a trace.
/// Logs each error status with its trace code.
pub(crate) async fn add_trace_code_header(request: Request, next: Next) -> Response {
    let trace_code = request_trace_code(request.extensions());
    let mut response = next.run(request).await;
    let status = response.status();
    if status.is_server_error() {
        error!(
            trace_code = %trace_code.as_deref().unwrap_or("-"),
            status = status.as_u16(),
            "request answered with a server error status"
        );
    } else if status.is_client_error() {
        warn!(
            trace_code = %trace_code.as_deref().unwrap_or("-"),
            status = status.as_u16(),
            "request answered with a client error status"
        );
    }
    if let Some(value) = trace_code.and_then(|code| HeaderValue::from_str(&code).ok()) {
        response.headers_mut().insert(TRACE_ID_HEADER, value);
    }
    response
}

#[cfg(test)]
#[path = "request_trace_code_tests.rs"]
pub(crate) mod tests;
