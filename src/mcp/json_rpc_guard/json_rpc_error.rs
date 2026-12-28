use axum::{
    Json,
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};
use rmcp::model::ErrorCode;
use serde_json::{Map, Value, json};

use crate::error_reply::JsonRpcRefusal;
use crate::request_trace_code::{request_trace_code, trace_code_or_random};

/// A 400 JSON-RPC error with the trace code in `data`, logged once with that code.
pub(super) fn json_rpc_error(parts: &Parts, refusal: JsonRpcRefusal, id: &Value) -> Response {
    let code = refusal.code();
    let trace_code = trace_code_or_random(request_trace_code(&parts.extensions));
    tracing::warn!(trace_code = %trace_code, code, "rejected mcp request body");
    let error =
        json!({ "code": code, "message": refusal.message(), "data": { "trace_id": trace_code } });
    let body = json!({ "jsonrpc": "2.0", "id": id, "error": error });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// The library's message for an unknown method is the bare method name. Says what is wrong with it.
pub(super) fn word_method_not_found(code: i64, error: &mut Map<String, Value>) {
    if code == i64::from(ErrorCode::METHOD_NOT_FOUND.0)
        && let Some(Value::String(message)) = error.get_mut("message")
    {
        message.insert_str(0, "Method not found: ");
    }
}
