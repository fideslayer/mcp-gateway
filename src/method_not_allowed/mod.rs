//! The one reply to a wrong request method, in place of axum's empty 405.
//!
//! Set it on each method router, not on a whole router: a router-wide fallback
//! replaces the CORS preflight reply of the OAuth routes.

use axum::{
    Json,
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tracing::warn;

use crate::gateway_request_trace::GatewayRequestSpan;

#[cfg(test)]
mod tests;

#[derive(Serialize)]
struct MethodNotAllowed {
    error: &'static str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    trace_code: Option<String>,
}

impl MethodNotAllowed {
    fn new(request: &Request, accepted: &str) -> Self {
        let trace_code = request
            .extensions()
            .get::<GatewayRequestSpan>()
            .and_then(GatewayRequestSpan::trace_code);
        warn!(
            method = %request.method(),
            path = %request.uri().path(),
            trace_code = %trace_code.as_deref().unwrap_or("-"),
            "method not allowed"
        );
        let mut message = format!("This address accepts only {accepted} requests.");
        if trace_code.is_some() {
            message.push_str(" If this keeps happening, report the trace code.");
        }
        Self {
            error: "method_not_allowed",
            message,
            trace_code,
        }
    }
}

impl IntoResponse for MethodNotAllowed {
    fn into_response(self) -> Response {
        (StatusCode::METHOD_NOT_ALLOWED, Json(self)).into_response()
    }
}

/// The fallback of a route that reads.
pub(crate) async fn get_only(request: Request) -> Response {
    MethodNotAllowed::new(&request, "GET and HEAD").into_response()
}

/// The fallback of a route that writes.
pub(crate) async fn post_only(request: Request) -> Response {
    MethodNotAllowed::new(&request, "POST").into_response()
}
