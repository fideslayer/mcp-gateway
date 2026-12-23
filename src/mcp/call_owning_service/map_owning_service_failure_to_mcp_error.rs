use crate::{
    gateway_request_trace::mark_request_span_failed, trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::{Level, error, event};

use super::{
    create_service_identity_assertion::ServiceIdentityAssertionError,
    request_trace_code::request_trace_code,
};
use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};
/// Logs a rejected call at a literal level; tracing needs the level constant.
macro_rules! log_rejection {
    ($level:path, $status:expr, $tool:expr, $body:expr) => {
        event!(
            $level,
            status = %$status,
            tool = %$tool.name,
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
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    let trace_code = request_trace_code(parts);
    error!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = %trace_code.as_deref().unwrap_or("-"),
        "owning service could not be reached"
    );
    mark_request_span_failed(&parts.extensions);
    let message = match (error.is_timeout(), tool.read_only) {
        (false, _) => "Service unavailable",
        (true, true) => "The service did not answer in time. Try again.",
        (true, false) => {
            "The service did not answer in time. The change may already be done. \
             Read the current state before you repeat the call."
        }
    };
    McpError::internal_error(message, None)
}

pub(crate) fn owning_service_rejected_request(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
    body: &Value,
    parts: &Parts,
) -> rmcp::model::CallToolResult {
    // The caller's request can cause these statuses; every other failed status is our fault.
    match status.as_u16() {
        400 | 403..=405 | 409 | 413 | 415 | 422 => log_rejection!(Level::WARN, status, tool, body),
        _ => {
            mark_request_span_failed(&parts.extensions);
            log_rejection!(Level::ERROR, status, tool, body)
        }
    }
    create_failed_mcp_tool_call_result(rejected_request_message(status, body))
}

/// Names the downstream HTTP status and error text so callers can act on them.
fn rejected_request_message(status: reqwest::StatusCode, body: &Value) -> String {
    match downstream_error_summary(body) {
        Some(error) => format!("Service request failed (HTTP {}): {error}", status.as_u16()),
        None => format!("Service request failed (HTTP {})", status.as_u16()),
    }
}

fn downstream_error_summary(body: &Value) -> Option<String> {
    let error = body
        .get("error")?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!error.is_empty()).then(|| error.chars().take(240).collect())
}

#[cfg(test)]
#[path = "fault_log_level_tests.rs"]
mod fault_log_level_tests;
#[cfg(test)]
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
