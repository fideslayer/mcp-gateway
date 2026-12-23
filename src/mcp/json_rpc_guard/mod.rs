use axum::{
    body::{Body, Bytes},
    extract::{
        DefaultBodyLimit, FromRequest, Request,
        rejection::{BytesRejection, FailedToBufferBody},
    },
    http::Method,
    middleware::Next,
    response::Response,
};
use serde_json::{Value, json};

use crate::gateway_request_trace::trace_code;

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
    let trace = trace_code(&parts.extensions);
    let bytes = match read_body(body).await {
        Ok(bytes) => bytes,
        Err(refusal) => return refusal.into_response_for(trace),
    };
    let value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) => value,
        Err(error) => return RequestRefusal::NotJson(error).into_response_for(trace),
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
    RequestRefusal::NotJsonRpc2 { id }.into_response_for(trace)
}

/// Buffers the body up to the guard limit; the limit travels as a request extension.
async fn read_body(body: Body) -> Result<Bytes, RequestRefusal> {
    let mut probe = Request::new(body);
    DefaultBodyLimit::max(MAX_REQUEST_BODY_BYTES).apply(&mut probe);
    Bytes::from_request(probe, &()).await.map_err(read_refusal)
}

/// A body that failed to read is too large only when the limit stopped it.
fn read_refusal(rejection: BytesRejection) -> RequestRefusal {
    match rejection {
        BytesRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_)) => {
            RequestRefusal::BodyTooLarge
        }
        other => RequestRefusal::BodyUnreadable(other),
    }
}

/// Adds the trace code to an error text and to `data`; without a trace both stay plain.
pub(crate) fn with_trace_code(message: &str, trace: Option<String>) -> (String, Option<Value>) {
    let Some(code) = trace else {
        return (message.to_owned(), None);
    };
    (
        format!("{message}; trace code {code}"),
        Some(json!({ "trace_code": code })),
    )
}
