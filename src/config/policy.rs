use std::net::SocketAddr;

use super::ConfigError;

pub(super) fn validate(
    bind: SocketAddr,
    require_auth: bool,
    allow_mutations: bool,
    issuer: &str,
    jwks_url: &str,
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
        && (!issuer.starts_with("https://")
            || !jwks_url.starts_with("https://")
            || !resource_uri.starts_with("https://"))
    {
        return Err(ConfigError::Invalid(
            "MCP_JWT_ISSUER/MCP_JWKS_URL/MCP_RESOURCE_URI",
            "production auth endpoints must use HTTPS".into(),
        ));
    }
    Ok(())
}
