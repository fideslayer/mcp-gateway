use std::sync::Arc;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Response,
};
use rand::{Rng, distr::Alphanumeric};
use reqwest::Url;
use serde::Deserialize;

use super::{
    browser_error_page::invalid_request_page, error_redirect::error_redirect,
    found_redirect::found_redirect, gateway_callback_uri::gateway_callback_uri,
    loopback_redirect_uri::is_loopback_redirect_uri, oauth_error::oauth_error,
    pending_authorization_store::PendingAuthorization,
};
use crate::mcp::AppState;

#[derive(Deserialize)]
pub struct AuthorizeQuery {
    client_id: Option<String>,
    redirect_uri: Option<String>,
    response_type: Option<String>,
    state: Option<String>,
    code_challenge: Option<String>,
    code_challenge_method: Option<String>,
    scope: Option<String>,
}

/// Starts the proxied login: the client's PKCE challenge goes to Auth0 unchanged.
pub async fn authorize(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AuthorizeQuery>,
) -> Response {
    // The approval page URL must be set, or the browser has no page to land on.
    let (Some(client_id), Some(_)) = (
        state.config.oauth_client_id.as_deref(),
        state.config.approval_page_url.as_deref(),
    ) else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    let Some(client_redirect_uri) = query
        .redirect_uri
        .filter(|uri| is_loopback_redirect_uri(uri))
    else {
        return invalid_request_page();
    };
    // RFC 6749 4.1.2.1: an unknown client_id must not redirect the browser.
    if query.client_id.as_deref() != Some(client_id) {
        return invalid_request_page();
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
    let Ok(mut auth0_url) = Url::parse(&format!(
        "{}/authorize",
        state.config.authorization_server.trim_end_matches('/')
    )) else {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error");
    };
    let gateway_state = rand::rng()
        .sample_iter(Alphanumeric)
        .take(43)
        .map(char::from)
        .collect::<String>();
    let scope = query.scope.unwrap_or_else(|| {
        format!(
            "openid profile email offline_access {} {}",
            state.config.required_scope, state.config.write_scope
        )
    });
    let callback = gateway_callback_uri(&state.config.resource_uri);
    auth0_url.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", callback.as_str()),
        ("state", gateway_state.as_str()),
        ("code_challenge", code_challenge.as_str()),
        ("code_challenge_method", "S256"),
        ("audience", state.config.resource_uri.as_str()),
        ("scope", scope.as_str()),
    ]);
    let pending = PendingAuthorization {
        client_redirect_uri,
        client_state: query.state,
    };
    if !state.oauth_pending.insert(gateway_state, pending) {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable");
    }
    found_redirect(auth0_url.as_str())
}
