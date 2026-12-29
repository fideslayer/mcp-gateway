use axum::{
    Json,
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use super::MAX_REQUEST_BODY_BYTES;
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

const INVALID_REQUEST: i64 = -32600;

/// A 413 JSON-RPC error for a body over the limit. The body is not read, so the id is null.
/// It names the limit, the next step and the trace code, so a caller can quote it.
pub(super) fn request_too_large(parts: &Parts) -> Response {
    let trace_code = trace_code_or_random(request_trace_code(&parts.extensions));
    tracing::warn!(limit_bytes = MAX_REQUEST_BODY_BYTES, trace_code = %trace_code, "rejected mcp request body: too large");
    let message = format!(
        "Request too large: the request body is over the {} MiB limit of the Gateway. \
         Send a smaller request; a run artifact file must be at most 5 MiB before base64 encoding. \
         Trace code: {trace_code}",
        MAX_REQUEST_BODY_BYTES / (1024 * 1024),
    );
    let error =
        json!({ "code": INVALID_REQUEST, "message": message, "data": { "trace_id": trace_code } });
    let body = json!({ "jsonrpc": "2.0", "id": Value::Null, "error": error });
    (StatusCode::PAYLOAD_TOO_LARGE, Json(body)).into_response()
}

#[cfg(test)]
mod tests;
