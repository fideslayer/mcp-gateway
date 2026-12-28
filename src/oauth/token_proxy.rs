use std::sync::Arc;

use axum::{
    extract::{Form, State, rejection::FormRejection},
    http::{HeaderValue, StatusCode, header::CONTENT_TYPE, request::Parts},
    response::Response,
};

use super::{
    discovery::oauth_endpoints::resolve,
    encode_form::encode_form,
    gateway_callback_uri::gateway_callback_uri,
    oauth_error::{form_refused, oauth_error},
    token_form_fields::token_form_fields,
    upstream_failure::{UpstreamFailure, relay, upstream_failed},
};
use crate::error_reply::OAuthError;
use crate::mcp::AppState;

/// Names this call in the logs.
const CALL: &str = "token request";

/// Forwards the token request to the token endpoint and returns its status and body unchanged.
pub async fn token(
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
    if !fields.iter().any(|(key, _)| key == "grant_type") {
        return oauth_error(StatusCode::BAD_REQUEST, OAuthError::InvalidRequest);
    }
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let form = token_form_fields(fields, client_id, &callback);
    let endpoints = resolve(&state).await;
    let sent = crate::gateway_observability::request(
        &state.client,
        reqwest::Method::POST,
        endpoints.token,
    )
    .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
    .body(encode_form(&form))
    .send()
    .await;
    let response = match sent {
        Ok(response) => response,
        Err(error) => {
            return upstream_failed(
                CALL,
                &UpstreamFailure::Unreachable(error),
                &parts.extensions,
            );
        }
    };
    let status = response.status();
    let body = match response.bytes().await {
        Ok(body) => body,
        Err(error) => {
            return upstream_failed(
                CALL,
                &UpstreamFailure::BodyUnreadable(status, error),
                &parts.extensions,
            );
        }
    };
    let mut answer = relay(CALL, status, body);
    let json = HeaderValue::from_static("application/json");
    answer.headers_mut().insert(CONTENT_TYPE, json);
    answer
}
