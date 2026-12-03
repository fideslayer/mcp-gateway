use rmcp::model::CallToolResult;

use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        available_mcp_tool_catalog::AvailableMcpTool,
        create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
    },
};

pub(super) fn missing_write_eligibility(
    tool: &AvailableMcpTool,
    principal: &AuthenticatedMcpPrincipal,
    write_scope: &str,
) -> Option<CallToolResult> {
    (!tool.read_only && !principal.can_write(write_scope))
        .then(|| create_failed_mcp_tool_call_result("Effective write capability missing"))
}

pub(super) fn missing_required_scope(
    principal: &AuthenticatedMcpPrincipal,
    required_scope: &str,
) -> Option<CallToolResult> {
    (!principal.scopes.iter().any(|scope| scope == required_scope))
        .then(|| create_failed_mcp_tool_call_result("Required scope missing"))
}
