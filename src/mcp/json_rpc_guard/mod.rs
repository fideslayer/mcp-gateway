use axum::{
    Json,
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use serde_json::{Value, json};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

/// Largest MCP request body. Same as the Registry route that takes run artifact uploads
/// (8 MiB): a 5 MiB file sent as base64 plus its JSON-RPC envelope. rmcp enforces the same
/// limit, see `streamable_http_config`.
pub(crate) const MAX_REQUEST_BODY_BYTES: usize = 8 * 1024 * 1024;
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;

#[cfg(test)]
#[path = "request_limit_tests.rs"]
mod request_limit_tests;

/// Answers malformed POST bodies with a JSON-RPC error, because rmcp returns plain text.
pub(crate) async fn reject_malformed_json_rpc(request: Request, next: Next) -> Response {
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let (parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, MAX_REQUEST_BODY_BYTES).await else {
        return request_too_large(&parts);
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(_) => {
            tracing::warn!(code = PARSE_ERROR, "rejected mcp request body: not json");
            return json_rpc_error(PARSE_ERROR, &Value::Null, "Parse error");
        }
    };
    if value.is_array() || value.get("jsonrpc") == Some(&json!("2.0")) {
        return next
            .run(axum::extract::Request::from_parts(parts, Body::from(bytes)))
            .await;
    }
    tracing::warn!(
        code = INVALID_REQUEST,
        "rejected mcp request: jsonrpc is not 2.0"
    );
    // JSON-RPC allows only a string, number or null id; anything else is answered with null.
    let id = match value.get("id") {
        Some(id @ (Value::String(_) | Value::Number(_))) => id.clone(),
        _ => Value::Null,
    };
    json_rpc_error(
        INVALID_REQUEST,
        &id,
        "Invalid Request: jsonrpc must be \"2.0\"",
    )
}

/// Answers a body over the limit with a JSON-RPC error that names the cause, the limit,
/// the next step and the trace code, so a caller can quote it. The body is not read, so the id is null.
fn request_too_large(parts: &Parts) -> Response {
    let trace_code = parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map_or_else(|| "-".to_owned(), |id| id.to_string());
    tracing::warn!(
        limit_bytes = MAX_REQUEST_BODY_BYTES,
        trace_code = %trace_code,
        "rejected mcp request body: too large"
    );
    let message = format!(
        "Request too large: the request body is over the {} MiB limit of the Gateway. \
         Send a smaller request; a run artifact file must be at most 5 MiB before base64 encoding. \
         Trace code: {trace_code}",
        MAX_REQUEST_BODY_BYTES / (1024 * 1024),
    );
    json_rpc_response(
        StatusCode::PAYLOAD_TOO_LARGE,
        INVALID_REQUEST,
        &Value::Null,
        &message,
    )
}

fn json_rpc_error(code: i64, id: &Value, message: &str) -> Response {
    json_rpc_response(StatusCode::BAD_REQUEST, code, id, message)
}

fn json_rpc_response(status: StatusCode, code: i64, id: &Value, message: &str) -> Response {
    let body = json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } });
    (status, Json(body)).into_response()
}
