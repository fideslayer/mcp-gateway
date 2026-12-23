use axum::{
    Json,
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use crate::request_trace_code::{request_trace_code, trace_error_fields, with_trace_code};

// Matches rmcp's DEFAULT_MAX_REQUEST_BODY_BYTES (rmcp 3.1.4, streamable_http_server/tower.rs).
const MAX_REQUEST_BODY_BYTES: usize = 4 * 1024 * 1024;
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;

/// Answers malformed POST bodies with a JSON-RPC error, because rmcp returns plain text.
pub(crate) async fn reject_malformed_json_rpc(request: Request, next: Next) -> Response {
    if request.method() != Method::POST {
        return next.run(request).await;
    }
    let trace_code = request_trace_code(request.extensions());
    let (parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, MAX_REQUEST_BODY_BYTES).await else {
        tracing::warn!(
            trace_code = %trace_code.as_deref().unwrap_or("-"),
            "rejected mcp request body: too large or unreadable"
        );
        return payload_too_large(trace_code.as_deref());
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(_) => {
            tracing::warn!(
                code = PARSE_ERROR,
                trace_code = %trace_code.as_deref().unwrap_or("-"),
                "rejected mcp request body: not json"
            );
            return json_rpc_error(
                PARSE_ERROR,
                &Value::Null,
                "Parse error",
                trace_code.as_deref(),
            );
        }
    };
    if value.is_array() || value.get("jsonrpc") == Some(&json!("2.0")) {
        return next
            .run(Request::from_parts(parts, Body::from(bytes)))
            .await;
    }
    tracing::warn!(
        code = INVALID_REQUEST,
        trace_code = %trace_code.as_deref().unwrap_or("-"),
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
        trace_code.as_deref(),
    )
}

fn payload_too_large(trace_code: Option<&str>) -> Response {
    match trace_code {
        Some(code) => {
            let text = with_trace_code("", Some(code));
            (StatusCode::PAYLOAD_TOO_LARGE, text).into_response()
        }
        None => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
    }
}

fn json_rpc_error(code: i64, id: &Value, message: &str, trace_code: Option<&str>) -> Response {
    let error = match trace_code {
        Some(trace_code) => {
            let (text, data) = trace_error_fields(message, None, trace_code);
            json!({ "code": code, "message": text, "data": data })
        }
        None => json!({ "code": code, "message": message }),
    };
    let body = json!({ "jsonrpc": "2.0", "id": id, "error": error });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}
