use reqwest::Url;

use super::GatewayConfigurationError;
use crate::request_trace_code::trace_code_or_random;

/// MCP_AUTHORIZATION_SERVER_INTERNAL_URL: where the gateway fetches OAuth discovery server-side.
/// Blank means not configured, and discovery uses MCP_AUTHORIZATION_SERVER. Must be https, or http
/// on loopback or with MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER. No query, fragment or userinfo.
/// The advertised issuer is unaffected.
pub(super) fn from_configured_value(
    value: Option<String>,
    allow_insecure: bool,
) -> Result<Option<String>, GatewayConfigurationError> {
    let Some(value) = value
        .map(|value| value.trim().trim_end_matches('/').to_owned())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    // shortcut: a startup error has no request, so its trace code is random and not in the logs, upgrade when startup logs get a trace id
    let invalid = |reason: &str| {
        Err(GatewayConfigurationError::Invalid(
            "MCP_AUTHORIZATION_SERVER_INTERNAL_URL",
            format!("{reason} (trace code {})", trace_code_or_random(None)),
        ))
    };
    let Ok(url) = Url::parse(&value) else {
        return invalid("not a URL");
    };
    if !matches!(url.scheme(), "http" | "https") {
        return invalid("must be http or https");
    }
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
    if url.scheme() == "http" && !loopback && !allow_insecure {
        return invalid(
            "plain http needs a loopback host or MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER",
        );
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
