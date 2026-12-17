use std::sync::Arc;

use axum::{
    extract::{Form, State},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::{encode_form::encode_form, oauth_error::oauth_error};
use crate::mcp::AppState;

/// RFC 7009 revocation. Forwards to Auth0 and returns Auth0's status and body unchanged.
pub async fn revoke(
    State(state): State<Arc<AppState>>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    if !fields.iter().any(|(key, _)| key == "token") {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let mut form: Vec<(String, String)> = fields
        .into_iter()
        .filter(|(key, _)| key != "client_id")
        .collect();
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
    let Ok(body) = response.bytes().await else {
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}
