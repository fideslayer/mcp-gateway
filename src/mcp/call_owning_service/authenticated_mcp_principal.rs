use super::tool_error::ToolError;

use crate::mcp::McpGateway;

impl McpGateway {
    pub(crate) fn authenticated_mcp_principal<'a>(
        &'a self,
        parts: &'a http::request::Parts,
    ) -> Result<&'a crate::auth::AuthenticatedMcpPrincipal, ToolError> {
        parts
            .extensions
            .get::<crate::auth::AuthenticatedMcpPrincipal>()
            .ok_or(ToolError::PrincipalMissing)
    }
}
