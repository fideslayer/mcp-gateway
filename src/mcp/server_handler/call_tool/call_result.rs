use rmcp::{ErrorData as McpError, model::CallToolResponse};

use crate::mcp::call_owning_service::tool_error::ToolError;
use crate::product_analytics::ToolCallOutcome;

/// The JSON-RPC reply, or the failed tool result, and the fixed cause to log for a failure.
pub(super) fn reply_and_reason(
    dispatched: Result<CallToolResponse, ToolError>,
    known_tool: bool,
) -> (Result<CallToolResponse, McpError>, Option<&'static str>) {
    match dispatched {
        Ok(reply) => (Ok(reply), None),
        Err(error) => {
            // A known tool that a non-writer cannot see is a missing write capability.
            let reason = match error.reason() {
                "tool_not_found" if known_tool => "write_capability_missing",
                reason => reason,
            };
            (ToolError::into_reply(error), Some(reason))
        }
    }
}

pub(super) fn tool_call_outcome(result: &Result<CallToolResponse, McpError>) -> ToolCallOutcome {
    match result {
        Ok(CallToolResponse::Complete(response)) if response.is_error == Some(true) => {
            ToolCallOutcome::Error
        }
        Err(_) => ToolCallOutcome::Error,
        Ok(_) => ToolCallOutcome::Ok,
    }
}

#[cfg(test)]
#[path = "dispatch_reason_tests.rs"]
mod dispatch_tests;
#[cfg(test)]
#[path = "call_result_tests.rs"]
mod tests;
