use reqwest::Url;
use serde::Deserialize;

use super::discover_authorization_server::DiscoveredEndpoints;

#[derive(Deserialize)]
struct OpenIdConfiguration {
    authorization_endpoint: Option<String>,
    token_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
}

/// Returns both required endpoints, or `None` when either one is missing or not a secure URL.
pub(crate) fn parse_openid_configuration(body: &[u8]) -> Option<DiscoveredEndpoints> {
    let document: OpenIdConfiguration = serde_json::from_slice(body).ok()?;
    Some(DiscoveredEndpoints {
        authorization_endpoint: document
            .authorization_endpoint
            .filter(|value| secure_url(value))?,
        token_endpoint: document.token_endpoint.filter(|value| secure_url(value))?,
        revocation_endpoint: document
            .revocation_endpoint
            .filter(|value| secure_url(value)),
    })
}

/// HTTPS, or plain HTTP to a loopback host, the same rule as the endpoint overrides.
fn secure_url(value: &str) -> bool {
    match Url::parse(value) {
        Ok(url) => match url.scheme() {
            "https" => true,
            "http" => matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")),
            _ => false,
        },
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests;
