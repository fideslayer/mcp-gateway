use axum::{
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::oauth_error::oauth_error_with_code;
use crate::error_reply::OAuthError;
use crate::error_reply::Relayed;
use crate::request_trace_code::current_trace_code;

/// Turns Auth0's revoke answer into the gateway answer.
/// `invalid_grant` and `invalid_token` mean the token is unknown, expired or already revoked:
/// RFC 7009 section 2.2 makes that a success. Every other answer passes through unchanged.
pub(super) async fn gateway_answer(response: reqwest::Response) -> Response {
    let status = response.status();
    let content_type = response.headers().get(CONTENT_TYPE).cloned();
    let Ok(body) = response.bytes().await else {
        return upstream_failed(status, "body_unreadable");
    };
    if status.is_server_error() {
        return upstream_failed(status, "upstream_5xx");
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

/// The 502 reply, with its cause logged under the same trace code.
fn upstream_failed(status: StatusCode, reason: &str) -> Response {
    let trace_code = current_trace_code();
    tracing::warn!(trace_code = %trace_code, upstream_status = %status, reason, "token revocation upstream failed");
    let error = OAuthError::TemporarilyUnavailable;
    oauth_error_with_code(StatusCode::BAD_GATEWAY, error, trace_code)
}

/// The Auth0 `error` code from a JSON body. Logs carry this code only, never the form or token.
fn auth0_error_code(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value["error"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "none".to_owned())
}
