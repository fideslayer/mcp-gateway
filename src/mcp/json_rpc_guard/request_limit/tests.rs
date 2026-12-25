use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    middleware::from_fn,
    response::Response,
    routing::post,
};
use serde_json::Value;
use tower::ServiceExt;

use crate::mcp::json_rpc_guard::{MAX_REQUEST_BODY_BYTES, reject_malformed_json_rpc};

/// Base64 length of a 5 MiB run artifact (the Registry file limit).
const MAX_ARTIFACT_BASE64_CHARS: usize = (5 * 1024 * 1024_usize).div_ceil(3) * 4;
const ENVELOPE_PREFIX: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"registry__upload_run_artifact","arguments":{"data_base64":""#;
const ENVELOPE_SUFFIX: &str = r#""}}}"#;

fn app() -> Router {
    Router::new()
        .route("/mcp", post(|| async { StatusCode::OK }))
        .layer(from_fn(reject_malformed_json_rpc))
}

/// A JSON-RPC tools/call whose base64 payload makes the whole body exactly `total_bytes` long.
fn call_of_total_size(total_bytes: usize) -> String {
    let payload = total_bytes - ENVELOPE_PREFIX.len() - ENVELOPE_SUFFIX.len();
    format!("{ENVELOPE_PREFIX}{}{ENVELOPE_SUFFIX}", "A".repeat(payload))
}

async fn post_body(body: String) -> Response {
    app()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn request_body_at_the_limit_is_passed_on() {
    let response = post_body(call_of_total_size(MAX_REQUEST_BODY_BYTES)).await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn run_artifact_at_the_file_limit_fits_in_one_request() {
    let body = call_of_total_size(
        ENVELOPE_PREFIX.len() + ENVELOPE_SUFFIX.len() + MAX_ARTIFACT_BASE64_CHARS,
    );

    let response = post_body(body).await;

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn request_body_over_the_limit_gets_a_json_rpc_error_with_the_limit_and_a_trace_code() {
    let response = post_body(call_of_total_size(MAX_REQUEST_BODY_BYTES + 1)).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: Value = serde_json::from_slice(&bytes).expect("the 413 answer is JSON");
    assert_eq!(json["jsonrpc"], "2.0");
    assert_eq!(json["error"]["code"], -32600);
    let message = json["error"]["message"].as_str().unwrap();
    assert!(message.contains("8 MiB limit"), "{message}");
    assert!(message.contains("at most 5 MiB"), "{message}");
    assert_eq!(
        json["error"]["data"]["trace_id"].as_str().unwrap().len(),
        32
    );
}
