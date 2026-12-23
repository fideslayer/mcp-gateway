use std::error::Error as _;

use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::Method,
    middleware::Next,
    response::{IntoResponse, Response},
};
use http_body_util::LengthLimitError;
use serde_json::{Value, json};

mod request_refusal;
#[cfg(test)]
mod tests;

use request_refusal::RequestRefusal;

// Matches rmcp's DEFAULT_MAX_REQUEST_BODY_BYTES (rmcp 3.1.4, streamable_http_server/tower.rs).
const MAX_REQUEST_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Answers malformed POST bodies with a JSON-RPC error, because rmcp returns plain text.
pub(crate) async fn reject_malformed_json_rpc(request: Request, next: Next) -> Response {
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let (parts, body) = request.into_parts();
    let bytes = match to_bytes(body, MAX_REQUEST_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(error) => return read_refusal(error).into_response(),
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(error) => return RequestRefusal::NotJson(error).into_response(),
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
    RequestRefusal::NotJsonRpc2 { id }.into_response()
}

/// A body that failed to read is too large only when the limit reader stopped it.
fn read_refusal(error: axum::Error) -> RequestRefusal {
    if error
        .source()
        .is_some_and(|source| source.is::<LengthLimitError>())
    {
        RequestRefusal::BodyTooLarge
    } else {
        RequestRefusal::BodyUnreadable(error)
    }
}
