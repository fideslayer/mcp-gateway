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
    pub auth_service_url: String,
    pub auth_service_api_key: String,
    pub authorization_server: String,
    pub required_scope: String,
    pub resource_uri: String,
    pub resource_metadata_url: String,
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
            .parse::<SocketAddr>()
            .map_err(|error| ConfigError::Invalid("MCP_GATEWAY_BIND", error.to_string()))?;
        let registry_url = std::env::var("REGISTRY_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8787".into())
            .trim_end_matches('/')
            .to_owned();
        let require_auth = env::parse_bool("MCP_REQUIRE_AUTH", true)?;
        let allow_mutations = env::parse_bool("MCP_ALLOW_MUTATIONS", false)?;
        let downstream_api_key = env::required("MCP_DOWNSTREAM_API_KEY")?;
        let downstream_context_secret = env::required("MCP_DOWNSTREAM_CONTEXT_SECRET")?;
        let auth_service_url = env::required_if_auth("AUTH_SERVICE_URL", require_auth)?;
        let auth_service_api_key = env::required_if_auth("AUTH_SERVICE_API_KEY", require_auth)?;
        let authorization_server = env::required_if_auth("MCP_AUTHORIZATION_SERVER", require_auth)?;
        let required_scope =
            std::env::var("MCP_REQUIRED_SCOPE").unwrap_or_else(|_| "fideslayer:read".into());
        let resource_uri = std::env::var("MCP_RESOURCE_URI")
            .unwrap_or_else(|_| "https://mcp.fideslayer.com".into());
        let resource_metadata_url =
            std::env::var("MCP_RESOURCE_METADATA_URL").unwrap_or_else(|_| {
                format!(
                    "{}/.well-known/oauth-protected-resource",
                    resource_uri.trim_end_matches('/')
                )
            });
        let service_base_urls = openapi::service_base_urls(&registry_url)?;
        policy::validate(
            bind,
            require_auth,
            allow_mutations,
            &auth_service_url,
            &authorization_server,
            &resource_uri,
        )?;
        Ok(Self {
            bind,
            require_auth,
            allow_mutations,
            downstream_api_key,
            downstream_context_secret,
            auth_service_url,
            auth_service_api_key,
            authorization_server,
            required_scope,
            resource_uri,
            resource_metadata_url,
            service_base_urls,
        })
    }
}

#[cfg(test)]
mod tests;
