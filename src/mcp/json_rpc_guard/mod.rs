use std::error::Error as _;

use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use http_body_util::LengthLimitError;
use serde_json::{Value, json};

use crate::error_reply::RefusalReason;

mod json_rpc_error;
#[cfg(test)]
mod tests;

use json_rpc_error::json_rpc_error;

// Matches rmcp's DEFAULT_MAX_REQUEST_BODY_BYTES (rmcp 3.1.4, streamable_http_server/tower.rs).
const MAX_REQUEST_BODY_BYTES: usize = 4 * 1024 * 1024;
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;

/// Answers malformed POST bodies with a JSON-RPC error, because rmcp returns plain text.
pub(crate) async fn reject_malformed_json_rpc(request: Request, next: Next) -> Response {
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let (parts, body) = request.into_parts();
    let bytes = match to_bytes(body, MAX_REQUEST_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(error) if error.source().is_some_and(|s| s.is::<LengthLimitError>()) => {
            // The refusal layer explains and logs this one.
            let mut response = StatusCode::PAYLOAD_TOO_LARGE.into_response();
            let reason = RefusalReason("mcp request body too large");
            response.extensions_mut().insert(reason);
            return response;
        }
        Err(_) => {
            let text = "Parse error: the request body could not be read. Send it again.";
            return json_rpc_error(&parts, PARSE_ERROR, &Value::Null, text);
        }
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(_) => {
            let text = "Parse error: the request body is not JSON. Send a JSON-RPC 2.0 message.";
            return json_rpc_error(&parts, PARSE_ERROR, &Value::Null, text);
        }
    };
    if value.is_array() || value.get("jsonrpc") == Some(&json!("2.0")) {
        return next
            .run(Request::from_parts(parts, Body::from(bytes)))
            .await;
    }
    // JSON-RPC allows only a string, number or null id; anything else is answered with null.
    let id = match value.get("id") {
        Some(id @ (Value::String(_) | Value::Number(_))) => id.clone(),
        _ => Value::Null,
    };
    let text = "Invalid Request: jsonrpc must be \"2.0\". Set it and send the message again.";
    json_rpc_error(&parts, INVALID_REQUEST, &id, text)
}
