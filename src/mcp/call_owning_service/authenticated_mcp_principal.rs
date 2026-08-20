use rmcp::ErrorData as McpError;

use crate::mcp::McpGateway;

impl McpGateway {
    pub(crate) fn authenticated_mcp_principal<'a>(
        &'a self,
        parts: &'a http::request::Parts,
    ) -> Result<&'a crate::auth::AuthenticatedMcpPrincipal, McpError> {
        parts
            .extensions
            .get::<crate::auth::AuthenticatedMcpPrincipal>()
            .ok_or_else(|| McpError::internal_error("Authentication context missing", None))
    }
}
