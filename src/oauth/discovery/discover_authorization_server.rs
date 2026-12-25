use std::time::{Duration, Instant};

use super::fetch_logging::{issuer_host_for_log, transport_error_kind};
use super::openid_configuration::{parse_openid_configuration, plain_http_remote_allowed};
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

/// Fetches the discovery document. A success is cached for the process. A failure is not cached.
pub(crate) async fn discover(state: &AppState) -> Option<DiscoveredEndpoints> {
    if let Some(cached) = state.oauth_discovery.get() {
        return Some(cached.clone());
    }
    let discovered = fetch(state).await?;
    let _ = state.oauth_discovery.set(discovered.clone());
    Some(discovered)
}

/// Discovery for revocation only. After a failure it returns `None` for `FAILURE_RETRY_DELAY`,
/// so revoke does not wait on a dead issuer on every call. Concurrent calls share one attempt.
/// Authorize and token are not affected.
pub(crate) async fn discover_for_revocation(state: &AppState) -> Option<DiscoveredEndpoints> {
    if let Some(cached) = state.oauth_discovery.get() {
        return Some(cached.clone());
    }
    let mut failed_at = state.oauth_discovery_failed_at.lock().await;
    if failed_at.is_some_and(|at| at.elapsed() < FAILURE_RETRY_DELAY) {
        return None;
    }
    let discovered = discover(state).await;
    *failed_at = match discovered {
        Some(_) => None,
        None => Some(Instant::now()),
    };
    discovered
}

async fn fetch(state: &AppState) -> Option<DiscoveredEndpoints> {
    let issuer = state.config.authorization_server.trim_end_matches('/');
    let fetch_base = state
        .config
        .authorization_server_internal_url
        .as_deref()
        .unwrap_or(issuer);
    let url = format!("{fetch_base}/.well-known/openid-configuration");
    let response =
        match crate::gateway_observability::request(&state.client, reqwest::Method::GET, url)
            .timeout(DISCOVERY_TIMEOUT)
            .send()
            .await
        {
            Ok(response) => response,
            Err(error) => {
                tracing::warn!(
                    issuer_host = %issuer_host_for_log(issuer),
                    reason = %transport_error_kind(&error),
                    "OAuth discovery request failed"
                );
                return None;
            }
        };
    if !response.status().is_success() {
        tracing::warn!(
            issuer_host = %issuer_host_for_log(issuer),
            status = %response.status(),
            "OAuth discovery returned a non-success status"
        );
        return None;
    }
    let body = match response.bytes().await {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(
                issuer_host = %issuer_host_for_log(issuer),
                reason = %transport_error_kind(&error),
                "OAuth discovery response body could not be read"
            );
            return None;
        }
    };
    let allow_plain_http_remote =
        plain_http_remote_allowed(issuer, state.config.allow_insecure_authorization_server);
    let Some(discovered) = parse_openid_configuration(&body, allow_plain_http_remote) else {
        tracing::warn!(
            issuer_host = %issuer_host_for_log(issuer),
            "OAuth discovery endpoints must be present and use HTTPS or loopback HTTP"
        );
        return None;
    };
    Some(discovered)
}
