use super::tool_error::ToolError;
use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

/// The error for a call whose owning service did not answer. A timed-out
/// change may already be done, so the caller must read state before it retries.
pub(super) fn unreachable_tool_error(tool: &AvailableMcpTool, error: &reqwest::Error) -> ToolError {
    match (error.is_timeout(), tool.read_only) {
        (false, _) => ToolError::ServiceUnreachable,
        (true, true) => ToolError::ReadTimedOut,
        (true, false) => ToolError::ChangeTimedOut,
    }
}
