use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

pub(crate) fn create_successful_mcp_tool_call_result(value: &Value) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(value.to_string())])
}

pub(crate) fn create_failed_mcp_tool_call_result(message: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message.into())])
}
