use std::net::SocketAddr;

use super::ConfigError;

pub(super) fn validate(
    bind: SocketAddr,
    require_auth: bool,
    allow_mutations: bool,
    auth_service_url: &str,
    authorization_server: &str,
    resource_uri: &str,
) -> Result<(), ConfigError> {
    if allow_mutations && !require_auth {
        return Err(ConfigError::Invalid(
            "MCP_ALLOW_MUTATIONS",
            "mutations require MCP_REQUIRE_AUTH=true".into(),
        ));
    }
    if !require_auth && !bind.ip().is_loopback() {
        return Err(ConfigError::Invalid(
            "MCP_REQUIRE_AUTH",
            "authentication may be disabled only on loopback".into(),
        ));
    }
    if require_auth
        && (!auth_service_url.starts_with("http://") && !auth_service_url.starts_with("https://"))
    {
        return Err(ConfigError::Invalid(
            "AUTH_SERVICE_URL",
            "must use HTTP or HTTPS".into(),
        ));
    }
    if require_auth
        && (!authorization_server.starts_with("https://") || !resource_uri.starts_with("https://"))
    {
        return Err(ConfigError::Invalid(
            "MCP_AUTHORIZATION_SERVER/MCP_RESOURCE_URI",
            "public authorization endpoints must use HTTPS".into(),
        ));
    }
    Ok(())
}
