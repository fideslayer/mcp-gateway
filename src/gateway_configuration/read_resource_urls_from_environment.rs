pub(super) fn resource_urls() -> (String, String) {
    let resource_uri =
        std::env::var("MCP_RESOURCE_URI").unwrap_or_else(|_| "https://mcp.fideslayer.com".into());
    let resource_metadata_url = std::env::var("MCP_RESOURCE_METADATA_URL").unwrap_or_else(|_| {
        format!(
            "{}/.well-known/oauth-protected-resource",
            resource_uri.trim_end_matches('/')
        )
    });
    (resource_uri, resource_metadata_url)
}
