//! The one place that puts `data.trace_id` into every JSON-RPC error on `/mcp`,
//! the MCP library's own included. It also words the library's unknown-method error,
//! which the library sends as a bare method name. The layer does this because rmcp dispatches
//! the standard methods (resources/read, prompts/list) itself, so an on_custom_request override
//! cannot reach them.

use axum::{
    body::{Body, Bytes, to_bytes},
    extract::Request,
    http::header::{CONTENT_LENGTH, CONTENT_TYPE},
    middleware::Next,
    response::Response,
};
use futures_util::StreamExt;
use rmcp::model::ErrorCode;
use serde_json::{Map, Value, json};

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
        parts.headers.remove(CONTENT_LENGTH);
        match to_bytes(body, usize::MAX).await {
            Ok(bytes) => Body::from(traced(&bytes, &trace_code).map_or(bytes, Bytes::from)),
            Err(error) => {
                tracing::error!(trace_code = %trace_code, %error, "mcp reply body failed");
                Body::from(read_failure_reply(&trace_code))
            }
        }
    };
    Response::from_parts(parts, body)
}

/// A JSON-RPC internal error with the trace code, for a reply whose body was lost.
pub(super) fn read_failure_reply(trace_code: &str) -> Vec<u8> {
    let reply = json!({"jsonrpc": "2.0", "id": null, "error": {
        "code": ErrorCode::INTERNAL_ERROR.0, "message": "Internal error",
        "data": {"trace_id": trace_code}}});
    serde_json::to_vec(&reply).unwrap_or_default()
}

/// The reply with the trace code and fixed wording. `None` leaves it unchanged.
pub(super) fn traced(message: &[u8], trace_code: &str) -> Option<Vec<u8>> {
    let Ok(mut reply) = serde_json::from_slice::<Value>(message) else {
        if !message.is_empty() {
            tracing::warn!(trace_code = %trace_code, "mcp reply is not JSON");
        }
        return None;
    };
    let error = reply.get_mut("error")?.as_object_mut()?;
    let code = error.get("code")?.as_i64()?;
    let worded = word_method_not_found(code, error);
    let data = error.entry("data").or_insert(Value::Null);
    if data.is_null() {
        *data = Value::Object(Map::new());
    } else if !data.is_object() {
        *data = json!({"value": std::mem::take(data)});
    }
    let data = data.as_object_mut();
    if data.as_ref().is_some_and(|d| d.contains_key("trace_id")) {
        return worded_only(worded, &reply, trace_code);
    }
    if code == i64::from(ErrorCode::INTERNAL_ERROR.0) {
        tracing::error!(trace_code = %trace_code, code, "mcp request answered with an error");
    } else {
        tracing::warn!(trace_code = %trace_code, code, "mcp request answered with an error");
    }
    let Some(data) = data else {
        return worded_only(worded, &reply, trace_code);
    };
    data.insert("trace_id".into(), trace_code.into());
    json_bytes(&reply, trace_code)
}

fn worded_only(worded: bool, reply: &Value, trace_code: &str) -> Option<Vec<u8>> {
    worded.then(|| json_bytes(reply, trace_code)).flatten()
}

fn json_bytes(reply: &Value, trace_code: &str) -> Option<Vec<u8>> {
    serde_json::to_vec(reply)
        .inspect_err(|error| {
            tracing::error!(trace_code = %trace_code, %error, "mcp reply could not be written");
        })
        .ok()
}
