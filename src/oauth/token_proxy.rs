use std::sync::Arc;

use axum::{
    extract::{Form, State},
    http::{HeaderMap, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::{
    discovery::oauth_endpoints::resolve, encode_form::encode_form,
    gateway_callback_uri::gateway_callback_uri, oauth_error::oauth_error,
    token_form_fields::token_form_fields,
};
use crate::mcp::AppState;

/// Forwards the token request to the token endpoint and returns its status and body unchanged.
pub async fn token(
    State(state): State<Arc<AppState>>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    if !fields.iter().any(|(key, _)| key == "grant_type") {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let form = token_form_fields(fields, client_id, &callback);
    let endpoints = resolve(&state).await;
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    let Ok(response) = state
        .client
        .post(endpoints.token)
        .headers(trace_headers)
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
