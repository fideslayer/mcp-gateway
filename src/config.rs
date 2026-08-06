use std::{env, net::SocketAddr};

use thiserror::Error;
mod policy;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub product_api_url: String,
    pub require_auth: bool,
    pub allow_mutations: bool,
    pub downstream_api_key: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwks_url: String,
    pub workspace_claim: String,
    pub required_scope: String,
    pub resource_uri: String,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let bind = env::var("MCP_GATEWAY_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".into())
            .parse::<std::net::SocketAddr>()
            .map_err(|e| ConfigError::Invalid("MCP_GATEWAY_BIND", e.to_string()))?;
        let product_api_url = env::var("PRODUCT_API_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8787".into())
            .trim_end_matches('/')
            .to_owned();
        let require_auth = parse_bool("MCP_REQUIRE_AUTH", true)?;
        let allow_mutations = parse_bool("MCP_ALLOW_MUTATIONS", false)?;
        let downstream_api_key = required_env("MCP_DOWNSTREAM_API_KEY")?;
        let jwt_issuer = required_if_auth("MCP_JWT_ISSUER", require_auth)?;
        let jwt_audience = required_if_auth("MCP_JWT_AUDIENCE", require_auth)?;
        let jwks_url = required_if_auth("MCP_JWKS_URL", require_auth)?;
        let workspace_claim =
            env::var("MCP_WORKSPACE_CLAIM").unwrap_or_else(|_| "workspace_id".into());
        let required_scope =
            env::var("MCP_REQUIRED_SCOPE").unwrap_or_else(|_| "fideslayer:read".into());
        let resource_uri =
            env::var("MCP_RESOURCE_URI").unwrap_or_else(|_| "https://mcp.fideslayer.com".into());
        if require_auth && (jwt_issuer.is_empty() || jwt_audience.is_empty() || jwks_url.is_empty())
        {
            return Err(ConfigError::Invalid(
                "MCP_JWT_*",
                "issuer, audience, and JWKS URL are required".into(),
            ));
        }
        policy::validate(
            bind,
            require_auth,
            allow_mutations,
            &jwt_issuer,
            &jwks_url,
            &resource_uri,
        )?;
        Ok(Self {
            bind,
            product_api_url,
            require_auth,
            allow_mutations,
            downstream_api_key,
            jwt_issuer,
            jwt_audience,
            jwks_url,
            workspace_claim,
            required_scope,
            resource_uri,
        })
    }
}

fn required_env(name: &'static str) -> Result<String, ConfigError> {
    env::var(name).map_err(|_| ConfigError::Invalid(name, "required".into()))
}

fn required_if_auth(name: &'static str, required: bool) -> Result<String, ConfigError> {
    if required {
        required_env(name)
    } else {
        Ok(String::new())
    }
}

fn parse_bool(name: &'static str, default: bool) -> Result<bool, ConfigError> {
    match env::var(name) {
        Ok(value) => value.parse().map_err(|_| ConfigError::Invalid(name, value)),
        Err(_) => Ok(default),
    }
}

#[cfg(test)]
mod tests;
