use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;

use super::{
    approval_token::{now_secs, open, random_string, spend},
    binding_cookie::with_cleared_binding,
    browser_error_page::expired_request_page,
    discovery::approved_authorize_url::approved_authorize_url,
    error_redirect::error_redirect,
    found_redirect::found_redirect,
    oauth_error::oauth_error,
    pending_authorization_store::PendingAuthorization,
};
use crate::mcp::AppState;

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
    let Some(auth0_url) = approved_authorize_url(
        &state,
        client_id,
        &gateway_state,
        &request.code_challenge,
        write_granted,
    )
    .await
    else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error");
    };
    with_cleared_binding(found_redirect(auth0_url.as_str()))
}
