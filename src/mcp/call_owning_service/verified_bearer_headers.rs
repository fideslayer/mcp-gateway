use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use http::{HeaderMap, header::AUTHORIZATION, request::Parts};
use rmcp::ErrorData as McpError;

/// Forward only the authenticated request's bearer, never arbitrary client headers.
pub(super) fn verified_bearer_headers(parts: &Parts) -> Result<HeaderMap, McpError> {
    let mut bearer = parts
        .headers
        .get(AUTHORIZATION)
        .cloned()
        .ok_or_else(|| McpError::invalid_request("Authentication context missing", None))?;
    bearer.set_sensitive(true);
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, bearer);
    Ok(headers)
}

/// Unscoped discovery and Registry workspace proxies need the caller bearer at Auth Service.
pub(super) fn discovery_bearer_headers(
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<HeaderMap, McpError> {
    if tool.requires_workspace_selection && !tool.proxies_caller_bearer {
        Ok(HeaderMap::new())
    } else {
        verified_bearer_headers(parts)
    }
}
