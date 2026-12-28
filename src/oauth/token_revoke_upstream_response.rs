use axum::{
    http::{Extensions, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};

use super::upstream_failure::{UpstreamFailure, relay, upstream_error_code, upstream_failed};

/// Names this call in the logs.
pub(super) const CALL: &str = "token revocation";

/// Turns Auth0's revoke answer into the gateway answer.
/// `invalid_grant` and `invalid_token` mean the token is unknown, expired or already revoked:
/// RFC 7009 section 2.2 makes that a success. Every other answer passes through unchanged.
pub(super) async fn gateway_answer(
    response: reqwest::Response,
    extensions: &Extensions,
) -> Response {
    let status = response.status();
    let content_type = response.headers().get(CONTENT_TYPE).cloned();
    let body = match response.bytes().await {
        Ok(body) => body,
        Err(error) => {
            return upstream_failed(
                CALL,
                &UpstreamFailure::BodyUnreadable(status, error),
                extensions,
            );
        }
    };
    if status.is_server_error() {
        return upstream_failed(CALL, &UpstreamFailure::ServerError(status), extensions);
    }
    let upstream_error = upstream_error_code(&body);
    if status == StatusCode::BAD_REQUEST
        && matches!(upstream_error.as_str(), "invalid_grant" | "invalid_token")
    {
        tracing::info!(upstream_error = %upstream_error, "token already revoked or unknown, answered 200");
        return StatusCode::OK.into_response();
    }
    let mut answer = relay(CALL, status, body);
    if let Some(value) = content_type {
        answer.headers_mut().insert(CONTENT_TYPE, value);
    }
    answer
}
