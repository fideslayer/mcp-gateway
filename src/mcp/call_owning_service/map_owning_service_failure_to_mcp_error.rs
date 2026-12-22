use crate::{
    gateway_request_trace::mark_request_span_failed, trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::warn;

use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};

use super::{
    create_service_identity_assertion::ServiceIdentityAssertionError,
    request_trace_code::request_trace_code,
};

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> McpError {
    warn!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    let trace_code = request_trace_code(parts);
    warn!(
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
    if status.is_server_error() {
        mark_request_span_failed(&parts.extensions);
    }
    warn!(
        %status,
        tool = %tool.name,
        downstream_error = ?downstream_error_summary(body),
        "owning service rejected request"
    );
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
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
