use std::{collections::BTreeMap, net::SocketAddr};

use thiserror::Error;

pub use posthog_configuration::PostHogConfiguration;

mod allowed_origins;
mod approval_page_url;
mod authorization_server_internal_url;
mod load_gateway_configuration_from_environment;
mod oauth;
mod oauth_client_id;
mod posthog_configuration;
mod read_gateway_configuration_environment;
mod read_resource_urls_from_environment;
mod read_service_base_urls_from_environment;
mod validate_gateway_configuration_security_policy;

#[derive(Clone)]
pub struct GatewayConfiguration {
    pub bind: SocketAddr,
    pub require_auth: bool,
    pub downstream_api_key: String,
    pub downstream_context_secret: String,
    pub auth_service_url: String,
    pub auth_service_api_key: String,
    pub authorization_server: String,
    /// MCP_AUTHORIZATION_SERVER_INTERNAL_URL: fetches discovery from this base URL instead of
    /// `authorization_server`. The advertised issuer is unchanged.
    pub authorization_server_internal_url: Option<String>,
    pub required_scope: String,
    pub write_scope: String,

    pub resource_uri: String,
    pub resource_metadata_url: String,
    pub allowed_origins: Vec<String>,
    pub service_base_urls: BTreeMap<String, String>,
    pub posthog: Option<PostHogConfiguration>,
    pub oauth_client_id: Option<String>,
    /// MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER: accept a remote plain-http issuer and, only for
    /// such an issuer, plain-http discovered OAuth endpoints.
    pub allow_insecure_authorization_server: bool,
    /// MCP_OAUTH_AUTHORIZE_URL: overrides the discovered authorization endpoint.
    pub oauth_authorize_url: Option<String>,
    /// MCP_OAUTH_TOKEN_URL: overrides the discovered token endpoint.
    pub oauth_token_url: Option<String>,
    /// MCP_OAUTH_REVOCATION_URL: overrides the discovered revocation endpoint.
    pub oauth_revocation_url: Option<String>,
    /// MCP_OAUTH_SEND_AUDIENCE: whether /oauth/authorize sends the `audience` parameter.
    pub oauth_send_audience: bool,
    /// Browser page where the person approves agent access (MCP_APPROVAL_PAGE_URL).
    pub approval_page_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum GatewayConfigurationError {
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
    #[error("invalid MCP_AUTHORIZATION_SERVER_INTERNAL_URL: not a URL (trace code {0})")]
    InternalUrlNotAUrl(String),
    #[error(
        "invalid MCP_AUTHORIZATION_SERVER_INTERNAL_URL: must be http or https (trace code {0})"
    )]
    InternalUrlNotHttp(String),
    #[error(
        "invalid MCP_AUTHORIZATION_SERVER_INTERNAL_URL: plain http needs a loopback host or MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER (trace code {0})"
    )]
    InternalUrlInsecureHttp(String),
    #[error(
        "invalid MCP_AUTHORIZATION_SERVER_INTERNAL_URL: must not contain a query, fragment or userinfo (trace code {0})"
    )]
    InternalUrlNotBare(String),
    #[error("invalid {name}: not valid UTF-8 (trace code {trace_code})")]
    NotUtf8 {
        name: &'static str,
        trace_code: String,
    },
}

#[cfg(test)]
mod allowed_origins_configuration_tests;
#[cfg(test)]
mod approval_page_url_tests;
#[cfg(test)]
mod auth_service_policy_configuration_tests;
#[cfg(test)]
mod authorization_server_internal_url_tests;
#[cfg(test)]
mod gateway_configuration_tests;
#[cfg(test)]
mod oauth_client_id_tests;
#[cfg(test)]
mod read_service_base_urls_from_environment_tests;
#[cfg(test)]
mod validate_gateway_configuration_security_policy_tests;
