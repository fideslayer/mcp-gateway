use reqwest::Url;

use super::GatewayConfigurationError;

/// MCP_AUTHORIZATION_SERVER_INTERNAL_URL: where the gateway fetches OAuth discovery server-side.
/// Blank means not configured, and discovery uses MCP_AUTHORIZATION_SERVER. Must be http or https
/// with no query, fragment or userinfo. The advertised issuer is unaffected.
pub(super) fn from_configured_value(
    value: Option<String>,
) -> Result<Option<String>, GatewayConfigurationError> {
    let Some(value) = value
        .map(|value| value.trim().trim_end_matches('/').to_owned())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    let invalid = |reason: &str| {
        Err(GatewayConfigurationError::Invalid(
            "MCP_AUTHORIZATION_SERVER_INTERNAL_URL",
            reason.to_owned(),
        ))
    };
    let Ok(url) = Url::parse(&value) else {
        return invalid("not a URL");
    };
    if !matches!(url.scheme(), "http" | "https") {
        return invalid("must be http or https");
    }
    if url.query().is_some()
        || url.fragment().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return invalid("must not contain a query, fragment or userinfo");
    }
    Ok(Some(value))
}
