use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use reqwest::Url;
use serde::Deserialize;

use super::{
    approval_token::{now_secs, open, random_string, spend},
    binding_cookie::with_cleared_binding,
    browser_error_page::expired_request_page,
    error_redirect::error_redirect,
    found_redirect::found_redirect,
    gateway_callback_uri::gateway_callback_uri,
    oauth_error::oauth_error,
    pending_authorization_store::PendingAuthorization,
};
use crate::mcp::AppState;

const PASSTHROUGH_SCOPES: &str = "openid profile email offline_access";

#[derive(Deserialize)]
pub struct ApproveQuery {
    approval: Option<String>,
    decision: Option<String>,
    preset: Option<String>,
}

/// Sends the browser to the approval page with `error=request_expired`; without that page, shows the gateway's own page.
fn expired_request(state: &AppState) -> Response {
    let url = state
        .config
        .approval_page_url
        .as_deref()
        .and_then(|page| Url::parse(page).ok());
    let Some(mut url) = url else {
        return expired_request_page();
    };
    url.query_pairs_mut()
        .append_pair("error", "request_expired");
    found_redirect(url.as_str())
}

pub async fn approve(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<ApproveQuery>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    let Some(request) = query
        .approval
        .as_deref()
        .and_then(|token| open(&state.config.downstream_context_secret, token, now_secs()))
    else {
        return with_cleared_binding(expired_request(&state));
    };
    if !spend(&state.oauth_pending, &headers, &request) {
        return with_cleared_binding(expired_request(&state));
    }
    let write_granted = match (query.decision.as_deref(), query.preset.as_deref()) {
        (Some("approve"), Some("limited")) => false,
        (Some("approve"), Some("same_as_you")) => true,
        (Some("deny"), _) => {
            let denied = error_redirect(
                &request.client_redirect_uri,
                request.client_state.as_deref(),
                "access_denied",
            );
            return with_cleared_binding(denied);
        }
        _ => {
            let invalid = error_redirect(
                &request.client_redirect_uri,
                request.client_state.as_deref(),
                "invalid_request",
            );
            return with_cleared_binding(invalid);
        }
    };
    let gateway_state = random_string(43);
    let pending = PendingAuthorization {
        client_redirect_uri: request.client_redirect_uri,
        client_state: request.client_state,
    };
    if !state.oauth_pending.insert(gateway_state.clone(), pending) {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable");
    }
    let (required, write) = (&state.config.required_scope, &state.config.write_scope);
    let scope = if write_granted {
        format!("{PASSTHROUGH_SCOPES} {required} {write}")
    } else {
        format!("{PASSTHROUGH_SCOPES} {required}")
    };
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let issuer = state.config.authorization_server.trim_end_matches('/');
    let Ok(mut auth0_url) = Url::parse(&format!("{issuer}/authorize")) else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error");
    };
    auth0_url.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", callback.as_str()),
        ("state", gateway_state.as_str()),
        ("code_challenge", request.code_challenge.as_str()),
        ("code_challenge_method", "S256"),
        ("audience", state.config.resource_uri.as_str()),
        ("scope", scope.as_str()),
    ]);
    with_cleared_binding(found_redirect(auth0_url.as_str()))
}
