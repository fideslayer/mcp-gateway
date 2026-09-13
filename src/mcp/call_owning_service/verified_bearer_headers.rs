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
