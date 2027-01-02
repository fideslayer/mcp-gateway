//! The one place that logs a failed OAuth upstream call under the request's trace code.
//! Logs carry the upstream `error` code only, never the form, the token or the URL.

use axum::{
    http::{Extensions, StatusCode},
    response::{IntoResponse, Response},
};

use super::oauth_error::oauth_error_with_code;
use crate::error_reply::{OAuthError, Relayed};
use crate::gateway_request_trace::mark_request_span_failed;
use crate::request_trace_code::current_trace_code;
use crate::trusted_http_client::transport_error_kind;

/// Why the upstream gave no answer that can be passed on.
pub(super) enum UpstreamFailure {
    Unreachable(reqwest::Error),
    BodyUnreadable(StatusCode, reqwest::Error),
    ServerError(StatusCode),
}

/// The 502 reply, with its cause logged under the same trace code.
pub(super) fn upstream_failed(
    call: &str,
    failure: &UpstreamFailure,
    extensions: &Extensions,
) -> Response {
    let (reason, status, error) = match failure {
        UpstreamFailure::Unreachable(error) => ("unreachable", None, Some(error)),
        UpstreamFailure::BodyUnreadable(status, error) => {
            ("body_unreadable", Some(status), Some(error))
        }
        UpstreamFailure::ServerError(status) => ("upstream_5xx", Some(status), None),
    };
    let trace_code = current_trace_code();
    tracing::warn!(
        trace_code = %trace_code,
        upstream_status = status.map(tracing::field::display),
        error_kind = error.map(transport_error_kind),
        reason,
        "{call} upstream failed"
    );
    mark_request_span_failed(extensions);
    let error = OAuthError::TemporarilyUnavailable;
    oauth_error_with_code(StatusCode::BAD_GATEWAY, error, trace_code)
}

/// The upstream answer, passed on unchanged. A refusal is logged with the trace code.
pub(super) fn relay(call: &str, status: StatusCode, body: axum::body::Bytes) -> Response {
    if status.is_server_error() {
        tracing::error!(
            trace_code = %current_trace_code(),
            upstream_status = %status,
            upstream_error = %upstream_error_code(&body),
            "{call} rejected upstream"
        );
    } else if !status.is_success() {
        tracing::warn!(
            trace_code = %current_trace_code(),
            upstream_status = %status,
            upstream_error = %upstream_error_code(&body),
            "{call} rejected upstream"
        );
    }
    let mut answer = (status, body).into_response();
    answer.extensions_mut().insert(Relayed);
    answer
}

/// The `error` code of a JSON body, or "none".
pub(super) fn upstream_error_code(body: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value["error"].as_str().map(str::to_owned))
        .unwrap_or_else(|| "none".to_owned())
}

#[cfg(test)]
#[path = "upstream_failure_tests.rs"]
mod upstream_failure_tests;
