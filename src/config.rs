use std::{collections::BTreeMap, net::SocketAddr};

use thiserror::Error;
mod env;
mod openapi;
mod policy;

#[derive(Clone)]
pub struct Config {
    pub bind: SocketAddr,

    pub require_auth: bool,
    pub allow_mutations: bool,
    pub downstream_api_key: String,
    pub downstream_context_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwks_url: String,
    pub workspace_claim: String,
    pub required_scope: String,
    pub resource_uri: String,
    pub service_base_urls: BTreeMap<String, String>,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let bind = std::env::var("MCP_GATEWAY_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".into())
            .parse::<std::net::SocketAddr>()
            .map_err(|e| ConfigError::Invalid("MCP_GATEWAY_BIND", e.to_string()))?;
        let product_api_url = std::env::var("PRODUCT_API_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8787".into())
            .trim_end_matches('/')
            .to_owned();
        let require_auth = env::parse_bool("MCP_REQUIRE_AUTH", true)?;
        let allow_mutations = env::parse_bool("MCP_ALLOW_MUTATIONS", false)?;
        let downstream_api_key = env::required("MCP_DOWNSTREAM_API_KEY")?;
        let downstream_context_secret = env::required("MCP_DOWNSTREAM_CONTEXT_SECRET")?;
        let jwt_issuer = env::required_if_auth("MCP_JWT_ISSUER", require_auth)?;
        let jwt_audience = env::required_if_auth("MCP_JWT_AUDIENCE", require_auth)?;
        let jwks_url = env::required_if_auth("MCP_JWKS_URL", require_auth)?;
        let workspace_claim =
            std::env::var("MCP_WORKSPACE_CLAIM").unwrap_or_else(|_| "workspace_id".into());
        let required_scope =
            std::env::var("MCP_REQUIRED_SCOPE").unwrap_or_else(|_| "fideslayer:read".into());
        let resource_uri = std::env::var("MCP_RESOURCE_URI")
            .unwrap_or_else(|_| "https://mcp.fideslayer.com".into());
        let service_base_urls = openapi::service_base_urls(&product_api_url)?;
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

            require_auth,
            allow_mutations,
            downstream_api_key,
            downstream_context_secret,
            jwt_issuer,
            jwt_audience,
            jwks_url,
            workspace_claim,
            required_scope,
            resource_uri,
            service_base_urls,
        })
    }
}

#[cfg(test)]
mod tests;
