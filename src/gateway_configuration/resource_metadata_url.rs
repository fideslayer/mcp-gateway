/// MCP_RESOURCE_METADATA_URL, else the protected-resource metadata path under the resource URI.
pub(super) fn from_environment(resource_uri: &str) -> String {
    std::env::var("MCP_RESOURCE_METADATA_URL").unwrap_or_else(|_| {
        format!(
            "{}/.well-known/oauth-protected-resource",
            resource_uri.trim_end_matches('/')
        )
    })
}
