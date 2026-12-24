use super::tool_error::ToolError;
use crate::{auth::AuthenticatedMcpPrincipal, mcp::available_mcp_tool_catalog::AvailableMcpTool};

pub(super) fn require_write_eligibility(
    tool: &AvailableMcpTool,
    principal: &AuthenticatedMcpPrincipal,
    write_scope: &str,
) -> Result<(), ToolError> {
    if !tool.read_only && !principal.can_write(write_scope) {
        return Err(ToolError::WriteCapabilityMissing);
    }
    Ok(())
}

pub(super) fn require_scope(
    principal: &AuthenticatedMcpPrincipal,
    required_scope: &str,
) -> Result<(), ToolError> {
    if !principal.scopes.iter().any(|scope| scope == required_scope) {
        return Err(ToolError::RequiredScopeMissing);
    }
    Ok(())
}
