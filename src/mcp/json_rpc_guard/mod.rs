use std::error::Error as _;

use axum::{
    body::{Body, to_bytes},
    extract::Request,
    http::Method,
    middleware::Next,
    response::Response,
};
use http_body_util::LengthLimitError;
use serde_json::{Value, json};

use crate::error_reply::JsonRpcRefusal;

mod json_rpc_error;
#[cfg(test)]
mod library_cause_tests;
#[cfg(test)]
mod library_reply_tests;
mod method_not_found_wording;
mod request_limit;
#[cfg(test)]
mod tests;
mod trace_event_stream;
mod trace_json_rpc_errors;
#[cfg(test)]
mod trace_json_rpc_errors_tests;

use json_rpc_error::json_rpc_error;
use request_limit::request_too_large;
pub(crate) use trace_json_rpc_errors::trace_json_rpc_errors;

/// Largest MCP request body: the Registry run artifact upload limit (8 MiB). rmcp reads the same limit.
pub(crate) const MAX_REQUEST_BODY_BYTES: usize = 8 * 1024 * 1024;
/// Answers malformed POST bodies with a JSON-RPC error, because rmcp returns plain text.
pub(crate) async fn reject_malformed_json_rpc(request: Request, next: Next) -> Response {
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let (parts, body) = request.into_parts();
    let bytes = match to_bytes(body, MAX_REQUEST_BODY_BYTES).await {
        Ok(bytes) => bytes,
        Err(error) if error.source().is_some_and(|s| s.is::<LengthLimitError>()) => {
            return request_too_large(&parts);
        }
        Err(_) => {
            return json_rpc_error(&parts, JsonRpcRefusal::BodyUnreadable, &Value::Null);
        }
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(_) => {
            return json_rpc_error(&parts, JsonRpcRefusal::NotJson, &Value::Null);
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
    json_rpc_error(&parts, JsonRpcRefusal::WrongVersion, &id)
}
