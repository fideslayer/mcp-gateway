use rmcp::ErrorData as McpError;
use tracing::warn;

use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};

use super::create_service_identity_assertion::ServiceIdentityAssertionError;

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
) -> McpError {
    warn!(%error, "signed service identity headers could not be created");
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
) -> McpError {
    warn!(%error, tool = %tool.name, "owning service could not be reached");
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_rejected_request(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
) -> rmcp::model::CallToolResult {
    warn!(%status, tool = %tool.name, "owning service rejected request");
    create_failed_mcp_tool_call_result("Service request failed")
}
