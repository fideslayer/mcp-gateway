use crate::gateway_request_trace::mark_request_span_failed;
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::warn;

use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};

use super::create_service_identity_assertion::ServiceIdentityAssertionError;

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: ServiceIdentityAssertionError,
    parts: &Parts,
    error: &ServiceIdentityAssertionError,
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
    warn!(%error, tool = %tool.name, "owning service could not be reached");
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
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
mod map_owning_service_failure_to_mcp_error_tests {
    use super::{downstream_error_summary, rejected_request_message};

    #[test]
    fn names_status_and_downstream_error_in_rejection_message() {
        assert_eq!(
            rejected_request_message(
                reqwest::StatusCode::BAD_REQUEST,
                &serde_json::json!({ "error": "only a ready local_agent Run accepts a submitted result" }),
            ),
            "Service request failed (HTTP 400): only a ready local_agent Run accepts a submitted result"
        );
        assert_eq!(
            rejected_request_message(reqwest::StatusCode::UNAUTHORIZED, &serde_json::json!({})),
            "Service request failed (HTTP 401)"
        );
    }

    #[test]
    fn summarizes_only_structured_downstream_error_messages() {
        assert_eq!(
            downstream_error_summary(&serde_json::json!({ "error": "invalid   environment" })),
            Some("invalid environment".into())
        );
        assert_eq!(
            downstream_error_summary(&serde_json::json!({ "detail": "ignored" })),
            None
        );
    }
}
