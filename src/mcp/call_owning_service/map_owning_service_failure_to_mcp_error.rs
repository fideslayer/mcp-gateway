use crate::{
    gateway_request_trace::{GatewayRequestSpan, mark_request_span_failed},
    trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::{Level, error, event};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use super::create_service_identity_assertion::ServiceIdentityAssertionError;
use super::rejected_request_message::{downstream_error_summary, rejected_request_message};
use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};

/// Logs a rejected call at a literal level; tracing needs the level constant.
macro_rules! log_rejection {
    ($level:path, $status:expr, $tool:expr, $body:expr, $trace:expr) => {
        event!(
            $level,
            status = %$status,
            tool = %$tool.name,
            trace_code = $trace,
            downstream_error = ?downstream_error_summary($body),
            "owning service rejected request"
        )
    };
}

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> McpError {
    error!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    service_unavailable(parts)
}

/// The request trace id, or `None` when no trace span exists.
fn trace_code_of(parts: &Parts) -> Option<String> {
    let span = parts.extensions.get::<GatewayRequestSpan>()?;
    let id = span.0.context().span().span_context().trace_id();
    (id != TraceId::INVALID).then(|| id.to_string())
}

/// `Service unavailable`, with the trace code when a trace span exists.
fn service_unavailable(parts: &Parts) -> McpError {
    let text = match trace_code_of(parts) {
        Some(id) => format!("Service unavailable. Trace code: {id}."),
        None => "Service unavailable".to_owned(),
    };
    McpError::internal_error(text, None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    error!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = %trace_code_of(parts).as_deref().unwrap_or("-"),
        "owning service could not be reached"
    );
    mark_request_span_failed(&parts.extensions);
    service_unavailable(parts)
}

pub(crate) fn owning_service_rejected_request(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
    body: &Value,
    parts: &Parts,
) -> rmcp::model::CallToolResult {
    let code = trace_code_of(parts);
    // The caller's request can cause these statuses; every other failed status is our fault.
    match status.as_u16() {
        400 | 403..=405 | 409 | 413 | 415 | 422 => {
            log_rejection!(Level::WARN, status, tool, body, code.as_deref())
        }
        _ => {
            mark_request_span_failed(&parts.extensions);
            log_rejection!(Level::ERROR, status, tool, body, code.as_deref())
        }
    }
    let message = rejected_request_message(status, body, code.as_deref(), tool.read_only);
    create_failed_mcp_tool_call_result(message)
}

#[cfg(test)]
#[path = "fault_log_level_tests.rs"]
mod fault_log_level_tests;
#[cfg(test)]
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
