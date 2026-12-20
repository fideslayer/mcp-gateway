use std::env;

use super::oauth_endpoint_override;
use crate::gateway_configuration::{
    GatewayConfigurationError, read_gateway_configuration_environment,
};

/// OAuth settings read from MCP_OAUTH_AUTHORIZE_URL, MCP_OAUTH_TOKEN_URL, MCP_OAUTH_REVOCATION_URL and MCP_OAUTH_SEND_AUDIENCE.
pub(in crate::gateway_configuration) struct OauthSettings {
    pub(in crate::gateway_configuration) authorize_url: Option<String>,
    pub(in crate::gateway_configuration) token_url: Option<String>,
    pub(in crate::gateway_configuration) revocation_url: Option<String>,
    pub(in crate::gateway_configuration) send_audience: bool,
}

pub(in crate::gateway_configuration) fn from_environment()
-> Result<OauthSettings, GatewayConfigurationError> {
    Ok(OauthSettings {
        authorize_url: oauth_endpoint_override::from_configured_value(
            "MCP_OAUTH_AUTHORIZE_URL",
            env::var("MCP_OAUTH_AUTHORIZE_URL").ok(),
        )?,
        token_url: oauth_endpoint_override::from_configured_value(
            "MCP_OAUTH_TOKEN_URL",
            env::var("MCP_OAUTH_TOKEN_URL").ok(),
        )?,
        revocation_url: oauth_endpoint_override::from_configured_value(
            "MCP_OAUTH_REVOCATION_URL",
            env::var("MCP_OAUTH_REVOCATION_URL").ok(),
        )?,
        send_audience: read_gateway_configuration_environment::parse_bool(
            "MCP_OAUTH_SEND_AUDIENCE",
            true,
        )?,
    })
}
