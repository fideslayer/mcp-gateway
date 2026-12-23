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
    let refusal = OAuthRefusal {
        error,
        trace_id: current_trace_code(),
    };
    let body = json!({
        "error": error.code(),
        "error_description": error.description(),
        "trace_id": refusal.trace_id,
    });
    let mut response = (status, Json(body)).into_response();
    response.extensions_mut().insert(refusal);
    response
}

/// The OAuth error for a form that could not be read.
pub(super) fn form_error(rejection: &FormRejection) -> OAuthError {
    match rejection {
        FormRejection::InvalidFormContentType(_) => OAuthError::NotAForm,
        _ if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE => OAuthError::TooLarge,
        _ => OAuthError::InvalidRequest,
    }
}
