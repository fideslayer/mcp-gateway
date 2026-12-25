use crate::{
    gateway_request_trace::mark_request_span_failed, request_trace_code::request_trace_code,
    trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use serde_json::Value;
use tracing::{Level, error, event};

use super::{
    create_service_identity_assertion::ServiceIdentityAssertionError, tool_error::ToolError,
    unreachable_tool_error::unreachable_tool_error,
};
use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
/// Logs a rejected call at a literal level; tracing needs the level constant.
macro_rules! log_rejection {
    ($level:path, $status:expr, $tool:expr, $body:expr, $trace_code:expr) => {
        event!(
            $level,
            status = %$status,
            tool = %$tool.name,
            downstream_error = ?downstream_error_summary($body),
            trace_code = %$trace_code,
            "owning service rejected request"
        )
    };
}

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> ToolError {
    error!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    ToolError::SignedIdentityUnavailable
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> ToolError {
    let trace_code = request_trace_code(&parts.extensions);
    error!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = %trace_code.as_deref().unwrap_or("-"),
        "owning service could not be reached"
    );
    mark_request_span_failed(&parts.extensions);
    unreachable_tool_error(tool, error)
}

pub(crate) fn owning_service_rejected_request(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
    body: &Value,
    parts: &Parts,
) -> ToolError {
    let trace_code = request_trace_code(&parts.extensions).unwrap_or_else(|| "-".into());
    if is_caller_fault(status) {
        log_rejection!(Level::WARN, status, tool, body, trace_code);
        return rejected_request_error(status, body);
    }
    mark_request_span_failed(&parts.extensions);
    log_rejection!(Level::ERROR, status, tool, body, trace_code);
    // Our fault: the caller gets the reply of a service that cannot be reached, not its text.
    ToolError::ServiceUnreachable
}

/// The caller's request can cause these statuses; every other failed status is our fault.
fn is_caller_fault(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 400 | 403..=405 | 409 | 413 | 415 | 422)
}

/// Names the downstream HTTP status and error text so callers can act on them.
fn rejected_request_error(status: reqwest::StatusCode, body: &Value) -> ToolError {
    ToolError::ServiceRequestFailed {
        status: status.as_u16(),
        detail: downstream_error_summary(body),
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
#[path = "our_fault_reply_tests.rs"]
mod our_fault_reply_tests;
#[cfg(test)]
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
