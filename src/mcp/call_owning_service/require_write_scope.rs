use rmcp::model::CallToolResult;

use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        available_mcp_tool_catalog::AvailableMcpTool,
        create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
    },
};

pub(super) fn missing_write_scope(
    tool: &AvailableMcpTool,
    principal: &AuthenticatedMcpPrincipal,
    write_scope: &str,
) -> Option<CallToolResult> {
    (!tool.read_only && !principal.scopes.iter().any(|scope| scope == write_scope))
        .then(|| create_failed_mcp_tool_call_result("Required write scope missing"))
}
