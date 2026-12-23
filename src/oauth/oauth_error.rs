use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::error_reply::OAuthRefusal;
use crate::request_trace_code::current_trace_code;

/// An OAuth error reply with its `error` code, what to do next and a trace code.
/// The refusal layer logs it once and shows a browser the error page instead.
pub(super) fn oauth_error(status: StatusCode, error: &'static str) -> Response {
    let refusal = OAuthRefusal {
        error,
        description: description(error),
        trace_id: current_trace_code(),
    };
    let body = json!({
        "error": error,
        "error_description": refusal.description,
        "trace_id": refusal.trace_id,
    });
    let mut response = (status, Json(body)).into_response();
    response.extensions_mut().insert(refusal);
    response
}

/// Fixed text for each code: no request data. RFC 6749 allows no quote or backslash.
fn description(error: &str) -> &'static str {
    match error {
        "oauth_not_configured" => {
            "Sign-in is not set up on our side. Try again later, or send us the trace code."
        }
        "invalid_request" => {
            "The sign-in request is not complete or not valid. Start sign-in again from your app."
        }
        "invalid_client_metadata" => {
            "The app registration could not be read. Send JSON with a redirect_uris list."
        }
        "invalid_redirect_uri" => {
            "A redirect address is not accepted. Check the redirect_uris and register again."
        }
        "temporarily_unavailable" => {
            "We cannot finish this right now. The fault is ours. Try again in a moment."
        }
        _ => "Something broke on our side. Try again in a moment.",
    }
}
