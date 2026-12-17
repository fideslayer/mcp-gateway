use std::time::{Duration, Instant};

use reqwest::Url;
use serde::Deserialize;

use crate::mcp::AppState;

const DISCOVERY_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a failed discovery suppresses new attempts.
const FAILURE_RETRY_DELAY: Duration = Duration::from_secs(60);

/// Endpoints read from the authorization server's OpenID configuration document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveredEndpoints {
    pub(crate) authorization_endpoint: String,
    pub(crate) token_endpoint: String,
    /// Optional in the document; revocation falls back to `{issuer}/oauth/revoke` without it.
    pub(crate) revocation_endpoint: Option<String>,
}

#[derive(Deserialize)]
struct OpenIdConfiguration {
    authorization_endpoint: Option<String>,
    token_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
}

/// Returns both required endpoints, or `None` when either one is missing or not an absolute URL.
pub(crate) fn parse_openid_configuration(body: &[u8]) -> Option<DiscoveredEndpoints> {
    let document: OpenIdConfiguration = serde_json::from_slice(body).ok()?;
    Some(DiscoveredEndpoints {
        authorization_endpoint: absolute_url(document.authorization_endpoint)?,
        token_endpoint: absolute_url(document.token_endpoint)?,
        revocation_endpoint: absolute_url(document.revocation_endpoint),
    })
}

fn absolute_url(value: Option<String>) -> Option<String> {
    value.filter(|candidate| Url::parse(candidate).is_ok())
}

/// Fetches the discovery document. A success is cached for the process.
/// A failure is remembered for `FAILURE_RETRY_DELAY`, so revoke does not wait on a dead issuer per call.
pub(crate) async fn discover(state: &AppState) -> Option<DiscoveredEndpoints> {
    if let Some(cached) = state.oauth_discovery.get() {
        return Some(cached.clone());
    }
    let failed_at = *state.oauth_discovery_failed_at.lock().unwrap();
    if failed_at.is_some_and(|at| at.elapsed() < FAILURE_RETRY_DELAY) {
        return None;
    }
    let discovered = fetch(state).await;
    *state.oauth_discovery_failed_at.lock().unwrap() = match discovered {
        Some(_) => None,
        None => Some(Instant::now()),
    };
    if let Some(found) = &discovered {
        let _ = state.oauth_discovery.set(found.clone());
    }
    discovered
}

async fn fetch(state: &AppState) -> Option<DiscoveredEndpoints> {
    let issuer = state.config.authorization_server.trim_end_matches('/');
    let response = state
        .client
        .get(format!("{issuer}/.well-known/openid-configuration"))
        .timeout(DISCOVERY_TIMEOUT)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        tracing::warn!(status = %response.status(), "OAuth discovery returned a non-success status");
        return None;
    }
    let body = response.bytes().await.ok()?;
    let Some(discovered) = parse_openid_configuration(&body) else {
        tracing::warn!("OAuth discovery document lacks a usable authorization or token endpoint");
        return None;
    };
    Some(discovered)
}
