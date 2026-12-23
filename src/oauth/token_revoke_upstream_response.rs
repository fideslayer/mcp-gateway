use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::oauth_error::oauth_error;
use crate::error_reply::OAuthError;
use crate::error_reply::Relayed;

/// Turns Auth0's revoke answer into the gateway answer.
/// `invalid_grant` and `invalid_token` mean the token is unknown, expired or already revoked:
/// RFC 7009 section 2.2 makes that a success. Every other answer passes through unchanged.
pub(super) async fn gateway_answer(response: reqwest::Response) -> Response {
    let status = response.status();
    let content_type = response.headers().get(CONTENT_TYPE).cloned();
    let Ok(body) = response.bytes().await else {
        tracing::warn!(upstream_status = %status, reason = "body_unreadable", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, OAuthError::TemporarilyUnavailable);
    };
    if status.is_server_error() {
        tracing::warn!(upstream_status = %status, reason = "upstream_5xx", "token revocation upstream failed");
        return oauth_error(StatusCode::BAD_GATEWAY, OAuthError::TemporarilyUnavailable);
    }
    let upstream_error = auth0_error_code(&body);
    if status == StatusCode::BAD_REQUEST
        && matches!(upstream_error.as_str(), "invalid_grant" | "invalid_token")
    {
        tracing::info!(upstream_error = %upstream_error, "token already revoked or unknown, answered 200");
        return StatusCode::OK.into_response();
    }
    if !status.is_success() {
        tracing::warn!(upstream_status = %status, upstream_error = %upstream_error, "token revocation rejected upstream");
    }
    let mut answer = (status, body).into_response();
    answer.extensions_mut().insert(Relayed);
    if let Some(value) = content_type {
        answer.headers_mut().insert(CONTENT_TYPE, value);
    }
    answer
}

/// The Auth0 `error` code from a JSON body. Logs carry this code only, never the form or token.
fn auth0_error_code(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value["error"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "none".to_owned())
}
