use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

/// The message for a call whose owning service did not answer. A timed-out
/// change may already be done, so the caller must read state before it retries.
pub(super) fn unreachable_error_message(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
) -> &'static str {
    match (error.is_timeout(), tool.read_only) {
        (false, _) => "Service unavailable",
        (true, true) => "The service did not answer in time. Try again.",
        (true, false) => {
            "The service did not answer in time. The change may already be done. \
             Read the current state before you repeat the call."
        }
    }
}
