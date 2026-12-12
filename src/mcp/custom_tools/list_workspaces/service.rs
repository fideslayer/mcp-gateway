use rmcp::model::CallToolResult;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
pub(crate) struct WorkspaceList {
    pub workspace_ids: Vec<String>,
}

use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
};

pub(crate) fn call(principal: &AuthenticatedMcpPrincipal) -> CallToolResult {
    create_successful_mcp_tool_call_result(
        serde_json::to_value(WorkspaceList {
            workspace_ids: principal.workspace_ids.clone(),
        })
        .expect("workspace list serialization"),
    )
    create_successful_mcp_tool_call_result(&json!({ "workspace_ids": principal.workspace_ids }))
}
