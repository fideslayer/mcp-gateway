use axum::{
    Json,
    extract::rejection::FormRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::error_reply::{OAuthError, OAuthRefusal};
use crate::request_trace_code::current_trace_code;

/// An OAuth error reply with its `error` code, what to do next and a trace code.
/// The refusal layer logs it once and shows a browser the error page instead.
pub(super) fn oauth_error(status: StatusCode, error: OAuthError) -> Response {
    oauth_error_with_code(status, error, current_trace_code())
}

/// `oauth_error` with the code that a cause log already carries.
pub(super) fn oauth_error_with_code(
    status: StatusCode,
    error: OAuthError,
    trace_id: String,
) -> Response {
    let refusal = OAuthRefusal { error, trace_id };
    let body = json!({
        "error": error.code(),
        "error_description": error.description(),
        "trace_id": refusal.trace_id,
    });
    let mut response = (status, Json(body)).into_response();
    response.extensions_mut().insert(refusal);
    response
}

/// The reply to a form that could not be read. RFC 6749 §5.2 answers a bad
/// token request with 400. An oversize one stays 413.
pub(super) fn form_refused(rejection: &FormRejection) -> Response {
    let too_large = rejection.status() == StatusCode::PAYLOAD_TOO_LARGE;
    let (status, error) = match rejection {
        _ if too_large => (StatusCode::PAYLOAD_TOO_LARGE, OAuthError::TooLarge),
        FormRejection::InvalidFormContentType(_) => (StatusCode::BAD_REQUEST, OAuthError::NotAForm),
        _ => (StatusCode::BAD_REQUEST, OAuthError::InvalidRequest),
    };
    oauth_error(status, error)
}
