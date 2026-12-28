use std::sync::Arc;

use axum::{
    extract::{Form, State, rejection::FormRejection},
    http::{StatusCode, request::Parts},
    response::Response,
};

use super::{
    discovery::oauth_endpoints::resolve_revocation,
    encode_form::encode_form,
    oauth_error::{form_refused, oauth_error},
    token_revoke_upstream_response::{CALL, gateway_answer},
    upstream_failure::{UpstreamFailure, upstream_failed},
};
use crate::error_reply::OAuthError;
use crate::mcp::AppState;

/// RFC 7009 revocation. Forwards only `token` and a known `token_type_hint` to Auth0,
/// with the configured public client. A malformed form answers 400 `invalid_request`,
/// an oversize one 413.
/// An access_token hint also returns 200, although Auth0 revokes refresh tokens only.
pub async fn revoke(
    State(state): State<Arc<AppState>>,
    parts: Parts,
    form: Result<Form<Vec<(String, String)>>, FormRejection>,
) -> Response {
    let Form(fields) = match form {
        Ok(form) => form,
        Err(rejection) => return form_refused(&rejection),
    };
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, OAuthError::NotConfigured);
    };
    let tokens: Vec<&String> = fields
        .iter()
        .filter(|(key, _)| key == "token")
        .map(|(_, value)| value)
        .collect();
    let [token] = tokens.as_slice() else {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRequest);
    };
    if token.is_empty() {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRequest);
    }
    let hints: Vec<&String> = fields
        .iter()
        .filter(|(key, _)| key == "token_type_hint")
        .map(|(_, value)| value)
        .collect();
    if hints.len() > 1 {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRequest);
    }
    let mut form = vec![("token".to_owned(), token.to_string())];
    if let Some(hint) = hints
        .first()
        .filter(|hint| matches!(hint.as_str(), "refresh_token" | "access_token"))
    {
        form.push(("token_type_hint".to_owned(), hint.to_string()));
    }
    form.push(("client_id".into(), client_id.into()));
    let upstream = resolve_revocation(&state).await;
    let sent =
        crate::gateway_observability::request(&state.client, reqwest::Method::POST, upstream)
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(encode_form(&form))
            .send()
            .await;
    match sent {
        Ok(response) => gateway_answer(response, &parts.extensions).await,
        Err(error) => upstream_failed(
            CALL,
            &UpstreamFailure::Unreachable(error),
            &parts.extensions,
        ),
    }
}
