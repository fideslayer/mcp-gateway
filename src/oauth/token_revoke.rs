use std::sync::Arc;

use axum::{
    extract::{Form, State},
    http::{HeaderMap, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::{
    discovery::oauth_endpoints::resolve_revocation, encode_form::encode_form,
    oauth_error::oauth_error,
};
use crate::mcp::AppState;

/// RFC 7009 revocation. Forwards only `token` and a known `token_type_hint` to Auth0,
/// with the configured public client. Auth0 answers 400 for an unknown or already revoked
/// token; RFC 7009 section 2.2 says that is still a success, so it maps to 200.
/// A 400 that names the client or the request is a gateway fault and passes through.
/// An access_token hint also returns 200, although Auth0 revokes refresh tokens only.
pub async fn revoke(
    State(state): State<Arc<AppState>>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let Some(client_id) = state.config.oauth_client_id.as_deref() else {
        return oauth_error(StatusCode::SERVICE_UNAVAILABLE, "oauth_not_configured");
    };
    let tokens: Vec<&String> = fields
        .iter()
        .filter(|(key, _)| key == "token")
        .map(|(_, value)| value)
        .collect();
    let [token] = tokens.as_slice() else {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    if token.is_empty() {
        return oauth_error(StatusCode::BAD_REQUEST, "invalid_request");
    }
    let mut form = vec![("token".to_owned(), token.to_string())];
    if let Some((_, hint)) = fields.iter().find(|(key, value)| {
        key == "token_type_hint" && matches!(value.as_str(), "refresh_token" | "access_token")
    }) {
        form.push(("token_type_hint".to_owned(), hint.clone()));
    }
    form.push(("client_id".into(), client_id.into()));
    let upstream = resolve_revocation(&state).await;
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    let Ok(response) = state
        .client
        .post(upstream)
        .headers(trace_headers)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(encode_form(&form))
        .send()
        .await
    else {
        tracing::warn!(reason = "unreachable", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    let status = response.status();
    let Ok(body) = response.bytes().await else {
        tracing::warn!(upstream_status = %status, reason = "body_unreadable", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    };
    let upstream_error = auth0_error_code(&body);
    if status == StatusCode::BAD_REQUEST
        && !matches!(
            upstream_error.as_str(),
            "invalid_client" | "invalid_request" | "unauthorized_client"
        )
    {
        tracing::warn!(upstream_status = 400, upstream_error = %upstream_error, "token revocation mapped to 200");
        return StatusCode::OK.into_response();
    }
    if status.is_server_error() {
        tracing::warn!(upstream_status = %status, reason = "upstream_5xx", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, "temporarily_unavailable");
    }
    if !status.is_success() {
        tracing::warn!(upstream_status = %status, upstream_error = %auth0_error_code(&body), "token revocation rejected upstream");
    }
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}

/// The Auth0 `error` code from a JSON body. Logs carry this code only, never the form or token.
fn auth0_error_code(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value["error"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "none".to_owned())
}
