use rmcp::model::CallToolResult;
use serde_json::json;

use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
};

pub(crate) fn call(principal: &AuthenticatedMcpPrincipal) -> CallToolResult {
    create_successful_mcp_tool_call_result(&json!({ "workspace_ids": principal.workspace_ids }))
}
