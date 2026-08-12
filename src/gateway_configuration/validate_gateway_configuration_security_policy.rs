use std::net::SocketAddr;

use super::GatewayConfigurationError;

pub(super) fn validate(
    bind: SocketAddr,
    require_auth: bool,
    allow_mutations: bool,
    auth_service_url: &str,
    authorization_server: &str,
    resource_uri: &str,
    allow_loopback_http_resource: bool,
) -> Result<(), GatewayConfigurationError> {
    if allow_mutations && !require_auth {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_ALLOW_MUTATIONS",
            "mutations require MCP_REQUIRE_AUTH=true".into(),
        ));
    }
    if !require_auth && !bind.ip().is_loopback() {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_REQUIRE_AUTH",
            "authentication may be disabled only on loopback".into(),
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
    if require_auth && !authorization_server.starts_with("https://") {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_AUTHORIZATION_SERVER",
            "public authorization endpoints must use HTTPS".into(),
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
