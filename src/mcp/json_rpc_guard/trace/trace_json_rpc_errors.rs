//! The one place that puts `data.trace_id` into every JSON-RPC error on `/mcp`,
//! the MCP library's own included. It also words the library's unknown-method error.

use axum::{
    body::{Body, Bytes, to_bytes},
    extract::Request,
    http::header::{CONTENT_LENGTH, CONTENT_TYPE},
    middleware::Next,
    response::Response,
};
use futures_util::StreamExt;
use rmcp::model::ErrorCode;
use serde_json::{Map, Value};

use super::method_not_found_wording::word_method_not_found;
use super::trace_event_stream::trace_events;
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

pub(crate) async fn trace_json_rpc_errors(request: Request, next: Next) -> Response {
    let trace_code = trace_code_or_random(request_trace_code(request.extensions()));
    let response = next.run(request).await;
    let content_type = response.headers().get(CONTENT_TYPE);
    let content_type = content_type.and_then(|value| value.to_str().ok());
    let is_json = content_type.is_some_and(|value| value.starts_with("application/json"));
    let is_stream = content_type.is_some_and(|value| value.starts_with("text/event-stream"));
    if !is_json && !is_stream {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let body = if is_stream {
        // The library sends one whole event in each chunk.
        Body::from_stream(
            body.into_data_stream()
                .map(move |chunk| chunk.map(|chunk| trace_events(chunk, &trace_code))),
        )
    } else {
        // The library's JSON replies are already whole in memory.
        match to_bytes(body, usize::MAX).await {
            Ok(bytes) => {
                parts.headers.remove(CONTENT_LENGTH);
                Body::from(traced(&bytes, &trace_code).map_or(bytes, Bytes::from))
            }
            Err(error) => {
                tracing::error!(trace_code = %trace_code, %error, "mcp reply body failed");
                Body::empty()
            }
        }
    };
    Response::from_parts(parts, body)
}

/// The message with the trace code added and its wording fixed. `None` leaves it
/// as it is: it is not an error, it has no code, or it already has a trace code
/// and needs no new wording. A reply that cannot take the code keeps only its
/// wording (its `data` is still logged).
pub(super) fn traced(message: &[u8], trace_code: &str) -> Option<Vec<u8>> {
    let mut message: Value = serde_json::from_slice(message).ok()?;
    let error = message.get_mut("error")?.as_object_mut()?;
    let code = error.get("code")?.as_i64()?;
    let worded = word_method_not_found(code, error);
    let data = error.entry("data").or_insert(Value::Null);
    if data.is_null() {
        *data = Value::Object(Map::new());
    }
    let data = data.as_object_mut();
    if data.as_ref().is_some_and(|d| d.contains_key("trace_id")) {
        return worded_only(worded, &message);
    }
    let text = "mcp request answered with an error";
    if code == i64::from(ErrorCode::INTERNAL_ERROR.0) {
        tracing::error!(trace_code = %trace_code, code, "{text}");
    } else {
        tracing::warn!(trace_code = %trace_code, code, "{text}");
    }
    let Some(data) = data else {
        return worded_only(worded, &message);
    };
    data.insert("trace_id".into(), trace_code.into());
    serde_json::to_vec(&message).ok()
}

fn worded_only(worded: bool, message: &Value) -> Option<Vec<u8>> {
    worded.then(|| serde_json::to_vec(message).ok()).flatten()
}
