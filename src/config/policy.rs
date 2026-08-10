use std::net::{IpAddr, SocketAddr};

use reqwest::Url;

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
        && (!authorization_server.starts_with("https://")
            || (!resource_uri.starts_with("https://") && !is_loopback_http_resource(resource_uri)))
    {
        return Err(ConfigError::Invalid(
            "MCP_AUTHORIZATION_SERVER/MCP_RESOURCE_URI",
            "public authorization endpoints must use HTTPS".into(),
        ));
    }
    Ok(())
}

fn is_loopback_http_resource(resource_uri: &str) -> bool {
    let Ok(url) = Url::parse(resource_uri) else {
        return false;
    };
    if url.scheme() != "http" {
        return false;
    }
    match url.host_str() {
        Some("localhost") => true,
        Some(host) => host
            .parse::<IpAddr>()
            .is_ok_and(|address| address.is_loopback()),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn allows_loopback_http_resource_with_https_authorizer() {
        assert!(
            validate(
                "127.0.0.1:8080".parse().unwrap(),
                true,
                false,
                "http://auth-service:8788",
                "https://issuer.example/",
                "http://127.0.0.1:8080/mcp",
            )
            .is_ok()
        );
    }
}
