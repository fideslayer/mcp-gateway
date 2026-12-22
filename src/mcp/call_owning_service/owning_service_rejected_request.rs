use crate::gateway_request_trace::mark_request_span_failed;
use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};
use http::request::Parts;
use serde_json::Value;
use tracing::warn;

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
