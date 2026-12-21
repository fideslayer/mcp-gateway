use reqwest::Url;
use serde::Deserialize;

use super::discover_authorization_server::DiscoveredEndpoints;

#[derive(Deserialize)]
struct OpenIdConfiguration {
    authorization_endpoint: Option<String>,
    token_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
}

/// Plain HTTP to a remote host is allowed only when the operator set
/// MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER and the issuer itself is plain HTTP.
/// An HTTPS issuer never advertises remote plain-HTTP endpoints.
pub(crate) fn plain_http_remote_allowed(issuer: &str, flag: bool) -> bool {
    flag && Url::parse(issuer).is_ok_and(|url| url.scheme() == "http")
}

/// Returns both required endpoints, or `None` when either one is missing or not allowed.
/// HTTPS and loopback HTTP are always allowed. Other plain-HTTP hosts need `allow_plain_http_remote`.
pub(crate) fn parse_openid_configuration(
    body: &[u8],
    allow_plain_http_remote: bool,
) -> Option<DiscoveredEndpoints> {
    let document: OpenIdConfiguration = serde_json::from_slice(body).ok()?;
    let allowed =
        |value: Option<String>| value.filter(|url| allowed_url(url, allow_plain_http_remote));
    Some(DiscoveredEndpoints {
        authorization_endpoint: allowed(document.authorization_endpoint)?,
        token_endpoint: allowed(document.token_endpoint)?,
        revocation_endpoint: allowed(document.revocation_endpoint),
    })
}

/// HTTPS, or plain HTTP to a loopback host. Other plain HTTP only when `allow_plain_http_remote`
/// is set. No other scheme.
fn allowed_url(value: &str, allow_plain_http_remote: bool) -> bool {
    match Url::parse(value) {
        Ok(url) => match url.scheme() {
            "https" => true,
            "http" => {
                allow_plain_http_remote
                    || matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
            }
            _ => false,
        },
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests;
