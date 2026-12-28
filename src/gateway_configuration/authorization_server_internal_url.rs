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
    let fail = |reason: &'static str,
                variant: fn(String) -> GatewayConfigurationError|
     -> Result<Option<String>, GatewayConfigurationError> {
        let trace_code = trace_code_or_random(None);
        tracing::error!(%trace_code, reason, "invalid MCP_AUTHORIZATION_SERVER_INTERNAL_URL");
        Err(variant(trace_code))
    };
    let Ok(url) = Url::parse(&value) else {
        return fail("not a URL", GatewayConfigurationError::InternalUrlNotAUrl);
    };
    if !matches!(url.scheme(), "http" | "https") {
        return fail(
            "must be http or https",
            GatewayConfigurationError::InternalUrlNotHttp,
        );
    }
    let loopback = matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
    if url.scheme() == "http" && !loopback && !allow_insecure {
        return fail(
            "plain http needs a loopback host or MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER",
            GatewayConfigurationError::InternalUrlInsecureHttp,
        );
    }
    if url.query().is_some()
        || url.fragment().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return fail(
            "must not contain a query, fragment or userinfo",
            GatewayConfigurationError::InternalUrlNotBare,
        );
    }
    Ok(Some(value))
}
