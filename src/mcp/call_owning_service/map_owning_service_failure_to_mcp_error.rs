use crate::{
    gateway_request_trace::mark_request_span_failed, trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::{Level, error, event};

use super::create_service_identity_assertion::ServiceIdentityAssertionError;
use super::rejected_request_message::{downstream_error_summary, rejected_request_message};
use super::trace_code::{service_unavailable, trace_code_of};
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
    error!(
        %error,
        trace_code = %trace_code_of(parts).as_deref().unwrap_or("-"),
        "signed service identity headers could not be created"
    );
    mark_request_span_failed(&parts.extensions);
    // The signing failure happens before the send, so no change can be applied yet.
    service_unavailable(parts, false)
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
    // Only a failure after the connect may have reached the service and applied a change.
    service_unavailable(parts, !tool.read_only && !error.is_connect())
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
