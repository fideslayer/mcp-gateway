use std::sync::Arc;

use axum::{
    extract::{Form, State, rejection::FormRejection},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::{
    discovery::oauth_endpoints::resolve,
    encode_form::encode_form,
    gateway_callback_uri::gateway_callback_uri,
    oauth_error::{form_error, oauth_error},
    token_form_fields::token_form_fields,
};
use crate::error_reply::OAuthError;
use crate::{error_reply::Relayed, mcp::AppState};

/// Forwards the token request to the token endpoint and returns its status and body unchanged.
pub async fn token(
    State(state): State<Arc<AppState>>,
    form: Result<Form<Vec<(String, String)>>, FormRejection>,
) -> Response {
    let Form(fields) = match form {
        Ok(form) => form,
        Err(rejection) => return oauth_error(rejection.status(), form_error(&rejection)),
    };
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, OAuthError::NotConfigured);
    };
    if !fields.iter().any(|(key, _)| key == "grant_type") {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRequest);
    }
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let form = token_form_fields(fields, client_id, &callback);
    let endpoints = resolve(&state).await;
    let Ok(response) = crate::gateway_observability::request(
        &state.client,
        reqwest::Method::POST,
        endpoints.token,
    )
    .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
    .body(encode_form(&form))
    .send()
    .await
    else {
        return oauth_error(StatusCode::BAD_GATEWAY, OAuthError::TemporarilyUnavailable);
    };
    let status = response.status();
    let Ok(body) = response.bytes().await else {
        return oauth_error(StatusCode::BAD_GATEWAY, OAuthError::TemporarilyUnavailable);
    };
    let mut answer = (status, [(CONTENT_TYPE, "application/json")], body).into_response();
    answer.extensions_mut().insert(Relayed);
    answer
}
