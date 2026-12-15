use std::{collections::BTreeMap, net::SocketAddr};

use thiserror::Error;

pub use posthog_configuration::PostHogConfiguration;

mod allowed_origins;
mod load_gateway_configuration_from_environment;
mod oauth_client_id;
mod posthog_configuration;
mod read_gateway_configuration_environment;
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
    pub required_scope: String,
    pub write_scope: String,

    pub resource_uri: String,
    pub resource_metadata_url: String,
    pub allowed_origins: Vec<String>,
    pub service_base_urls: BTreeMap<String, String>,
    pub posthog: Option<PostHogConfiguration>,
    pub oauth_client_id: Option<String>,
}

#[derive(Debug, Error)]
pub enum GatewayConfigurationError {
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
}

#[cfg(test)]
mod allowed_origins_configuration_tests;
#[cfg(test)]
mod allowed_origins_tests;
#[cfg(test)]
mod gateway_configuration_tests;
#[cfg(test)]
mod oauth_client_id_tests;
#[cfg(test)]
mod read_service_base_urls_from_environment_tests;
#[cfg(test)]
mod validate_gateway_configuration_security_policy_tests;
