use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::{StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Response},
};
use reqwest::Url;

use super::authorize_query::AuthorizeQuery;
use super::{
    approval_token::{ApprovalRequest, approval_key, now_secs, random_string, seal},
    binding_cookie::{APPROVAL_TTL_SECS, binding_cookie},
    browser_error_page::{client_metadata_page, invalid_request_page},
    client_metadata::is_known_client,
    client_redirect_uri::is_allowed_client_redirect_uri,
    error_redirect::error_redirect,
    found_redirect::found_redirect,
    oauth_error::oauth_error,
    pending_authorization_store::PendingAuthorization,
};
use crate::error_reply::OAuthError;
use crate::mcp::AppState;

/// Validates the client request, then sends the person to the approval page. Auth0 is not contacted yet.
pub async fn authorize(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AuthorizeQuery>,
) -> Response {
    let (Some(client_id), Some(approval_page)) = (
        state.config.oauth_client_id.as_deref(),
        state.config.approval_page_url.as_deref(),
    ) else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, OAuthError::NotConfigured);
    };
    let Some(client_redirect_uri) = query
        .redirect_uri
        .filter(|uri| is_allowed_client_redirect_uri(uri))
    else {
        return invalid_request_page();
    };
    // RFC 6749 4.1.2.1: an unknown client_id must not redirect the browser.
    match is_known_client(query.client_id.as_deref(), client_id, &client_redirect_uri).await {
        Ok(true) => {}
        Ok(false) => return invalid_request_page(),
        Err(_) => return client_metadata_page(),
    }
    let client_state = query.state.as_deref();
    if query.response_type.as_deref() != Some("code") {
        return error_redirect(
            &client_redirect_uri,
            client_state,
            "unsupported_response_type",
        );
    }
    if query.code_challenge_method.as_deref() != Some("S256") {
        return error_redirect(&client_redirect_uri, client_state, "invalid_request");
    }
    let Some(code_challenge) = query.code_challenge.filter(|value| !value.is_empty()) else {
        return error_redirect(&client_redirect_uri, client_state, "invalid_request");
    };
    let Some(now) = now_secs() else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, OAuthError::ServerError);
    };
    let request = ApprovalRequest {
        client_redirect_uri,
        client_state: query.state,
        code_challenge,
        binding: random_string(32),
        expires_at: now + APPROVAL_TTL_SECS,
    };
    let pending = PendingAuthorization {
        client_redirect_uri: request.client_redirect_uri.clone(),
        client_state: request.client_state.clone(),
    };
    if !state
        .oauth_pending
        .insert(approval_key(&request.binding), pending)
    {
        return oauth_error(
            StatusCode::SERVICE_UNAVAILABLE,
            OAuthError::TemporarilyUnavailable,
        );
    }
    let Some(token) = seal(&state.config.downstream_context_secret, &request) else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, OAuthError::ServerError);
    };
    let Ok(mut approval_url) = Url::parse(approval_page) else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, OAuthError::NotConfigured);
    };
    approval_url
        .query_pairs_mut()
        .append_pair("approval", &token)
        .append_pair("redirect_uri", &request.client_redirect_uri);
    let mut response = found_redirect(approval_url.as_str());
    response
        .headers_mut()
        .append(SET_COOKIE, binding_cookie(&request.binding));
    response.into_response()
}
