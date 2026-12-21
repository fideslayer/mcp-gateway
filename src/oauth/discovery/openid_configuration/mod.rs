use reqwest::Url;
use serde::Deserialize;

use super::discover_authorization_server::DiscoveredEndpoints;

#[derive(Deserialize)]
struct OpenIdConfiguration {
    authorization_endpoint: Option<String>,
    token_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
}

/// Returns both required endpoints, or `None` when either one is missing or not allowed.
/// `allow_insecure` (MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER) also allows plain HTTP to a remote host.
pub(crate) fn parse_openid_configuration(
    body: &[u8],
    allow_insecure: bool,
) -> Option<DiscoveredEndpoints> {
    let document: OpenIdConfiguration = serde_json::from_slice(body).ok()?;
    let allowed = |value: Option<String>| value.filter(|url| allowed_url(url, allow_insecure));
    Some(DiscoveredEndpoints {
        authorization_endpoint: allowed(document.authorization_endpoint)?,
        token_endpoint: allowed(document.token_endpoint)?,
        revocation_endpoint: allowed(document.revocation_endpoint),
    })
}

/// HTTPS, or plain HTTP to a loopback host, the same rule as the endpoint overrides.
/// Plain HTTP to any host only when `allow_insecure` is set. No other scheme.
fn allowed_url(value: &str, allow_insecure: bool) -> bool {
    match Url::parse(value) {
        Ok(url) => match url.scheme() {
            "https" => true,
            "http" => {
                allow_insecure
                    || matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
            }
            _ => false,
        },
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests;
