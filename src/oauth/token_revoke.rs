use std::sync::Arc;

use axum::{
    extract::{Form, State},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::{encode_form::encode_form, oauth_error::oauth_error};
use crate::mcp::AppState;

/// RFC 7009 revocation. Forwards only `token` and a known `token_type_hint` to Auth0,
/// with the configured public client. Auth0 answers 400 for an unknown or already revoked
/// token; RFC 7009 section 2.2 says that is still a success, so it maps to 200.
pub async fn revoke(
    State(state): State<Arc<AppState>>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    let Some((_, token)) = fields
        .iter()
        .find(|(key, value)| key == "token" && !value.is_empty())
    else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    let mut form = vec![("token".to_owned(), token.clone())];
    if let Some((_, hint)) = fields.iter().find(|(key, value)| {
        key == "token_type_hint" && matches!(value.as_str(), "refresh_token" | "access_token")
    }) {
        form.push(("token_type_hint".to_owned(), hint.clone()));
    }
    form.push(("client_id".into(), client_id.into()));
    let upstream = format!(
        "{}/oauth/revoke",
        state.config.authorization_server.trim_end_matches('/')
    );
    let Ok(response) = state
        .client
        .post(upstream)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(encode_form(&form))
        .send()
        .await
    else {
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    let status = response.status();
    if status == StatusCode::BAD_REQUEST {
        return StatusCode::OK.into_response();
    }
    if status.is_server_error() {
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    }
    let Ok(body) = response.bytes().await else {
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}
