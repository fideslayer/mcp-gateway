use reqwest::Url;

use super::GatewayConfigurationError;

/// MCP_APPROVAL_PAGE_URL: where the browser approves agent access. Blank means not configured.
/// Must be https, or http to a loopback host for local development.
pub(super) fn from_configured_value(
    value: Option<String>,
) -> Result<Option<String>, GatewayConfigurationError> {
    let Some(value) = value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    let invalid = |reason: &str| {
        Err(GatewayConfigurationError::Invalid(
            "MCP_APPROVAL_PAGE_URL",
            reason.to_owned(),
        ))
    };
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
