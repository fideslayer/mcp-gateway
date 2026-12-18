use super::GatewayConfigurationError;

pub(super) fn validate(
    require_auth: bool,
    auth_service_url: &str,
    authorization_server: &str,
    resource_uri: &str,
    allow_loopback_http_resource: bool,
    allow_insecure_authorization_server: bool,
) -> Result<(), GatewayConfigurationError> {
    if !require_auth {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_REQUIRE_AUTH",
            "authentication is required for every MCP gateway deployment".into(),
        ));
    }
    if require_auth
        && (!auth_service_url.starts_with("http://") && !auth_service_url.starts_with("https://"))
    {
        return Err(GatewayConfigurationError::Invalid(
            "AUTH_SERVICE_URL",
            "must use HTTP or HTTPS".into(),
        ));
    }
    let loopback_authorization_server = authorization_server.starts_with("http://127.0.0.1:")
        || authorization_server.starts_with("http://localhost:");
    if require_auth
        && !authorization_server.starts_with("https://")
        && !(allow_loopback_http_resource && loopback_authorization_server)
        && !(allow_insecure_authorization_server && authorization_server.starts_with("http://"))
    {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_AUTHORIZATION_SERVER",
            "must use HTTPS unless MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER=true, or MCP_ALLOW_LOOPBACK_HTTP_RESOURCE=true and targets loopback"
                .into(),
        ));
    }
    let loopback_resource = resource_uri.starts_with("http://127.0.0.1/")
        || resource_uri.starts_with("http://127.0.0.1:")
        || resource_uri.starts_with("http://localhost/")
        || resource_uri.starts_with("http://localhost:");
    if require_auth
        && !resource_uri.starts_with("https://")
        && !(allow_loopback_http_resource && loopback_resource)
    {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_RESOURCE_URI",
            "must use HTTPS unless MCP_ALLOW_LOOPBACK_HTTP_RESOURCE=true and targets loopback"
                .into(),
        ));
    }
    Ok(())
}
