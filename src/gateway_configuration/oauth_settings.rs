use std::env;

use super::{
    GatewayConfigurationError, oauth_endpoint_override, read_gateway_configuration_environment,
};

/// OAuth settings read from MCP_OAUTH_AUTHORIZE_URL, MCP_OAUTH_TOKEN_URL and MCP_OAUTH_SEND_AUDIENCE.
pub(super) struct OauthSettings {
    pub(super) authorize_url: Option<String>,
    pub(super) token_url: Option<String>,
    pub(super) send_audience: bool,
}

pub(super) fn from_environment() -> Result<OauthSettings, GatewayConfigurationError> {
    Ok(OauthSettings {
        authorize_url: oauth_endpoint_override::from_configured_value(
            "MCP_OAUTH_AUTHORIZE_URL",
            env::var("MCP_OAUTH_AUTHORIZE_URL").ok(),
        )?,
        token_url: oauth_endpoint_override::from_configured_value(
            "MCP_OAUTH_TOKEN_URL",
            env::var("MCP_OAUTH_TOKEN_URL").ok(),
        )?,
        send_audience: read_gateway_configuration_environment::parse_bool(
            "MCP_OAUTH_SEND_AUDIENCE",
            true,
        )?,
    })
}
