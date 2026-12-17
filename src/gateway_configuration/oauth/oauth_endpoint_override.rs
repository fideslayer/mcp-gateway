use reqwest::Url;

use crate::gateway_configuration::GatewayConfigurationError;

/// Optional OAuth endpoint URL (MCP_OAUTH_AUTHORIZE_URL, MCP_OAUTH_TOKEN_URL).
/// Blank means not set. Must be https, or http to a loopback host for local development.
pub(super) fn from_configured_value(
    name: &'static str,
    value: Option<String>,
) -> Result<Option<String>, GatewayConfigurationError> {
    let Some(value) = value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    let invalid = |reason: &str| Err(GatewayConfigurationError::Invalid(name, reason.to_owned()));
    let Ok(url) = Url::parse(&value) else {
        return invalid("not a URL");
    };
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
    if url.scheme() != "https" && !(url.scheme() == "http" && loopback) {
        return invalid("must be https, or http on loopback");
    }
    if url.fragment().is_some() || !url.username().is_empty() || url.password().is_some() {
        return invalid("must not contain a fragment or userinfo");
    }
    Ok(Some(value))
}
