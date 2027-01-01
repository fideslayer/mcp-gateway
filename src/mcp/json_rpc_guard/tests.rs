use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{Request, StatusCode},
    middleware::from_fn,
    routing::post,
};
use futures_util::stream;
use serde_json::Value;
use tower::ServiceExt;

use super::{MAX_REQUEST_BODY_BYTES, reject_malformed_json_rpc, trace_json_rpc_errors};
use crate::{auth::log_buffer_test_support::LogBuffer, error_reply::explain_refusals};

async fn send(body: Body) -> (StatusCode, Value) {
    let app = Router::new()
        .route("/mcp", post(|| async { "ok" }))
        .layer(from_fn(reject_malformed_json_rpc));
    let request = Request::post("/mcp").body(body).unwrap();
    let response = explain_refusals(app).oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn each_json_rpc_error_carries_a_trace_code() {
    for (body, code, id) in [
        ("{not json", -32700, Value::Null),
        (r#"{"id":7}"#, -32600, 7.into()),
    ] {
        let (status, reply) = send(Body::from(body)).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(reply["jsonrpc"], "2.0");
        assert_eq!(reply["id"], id);
        assert_eq!(reply["error"]["code"], code);
        assert_eq!(
            reply["error"]["data"]["trace_id"].as_str().unwrap().len(),
            32
        );
    }
}

#[tokio::test]
async fn an_unreadable_body_is_not_reported_as_too_large() {
    let broken = stream::iter([Err::<Bytes, _>(std::io::Error::other("cut off"))]);

    let (status, reply) = send(Body::from_stream(broken)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let message = reply["error"]["message"].as_str().unwrap();
    assert!(message.contains("could not be read"), "{message}");
    assert!(!message.contains("cut off"), "{message}");
}

#[tokio::test]
async fn a_body_over_the_limit_is_too_large() {
    let body = Body::from(vec![b' '; MAX_REQUEST_BODY_BYTES + 1]);

    let (status, reply) = send(body).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let message = reply["error"]["message"].as_str().unwrap();
    assert!(message.contains("8 MiB limit"), "{message}");
    assert_eq!(
        reply["error"]["data"]["trace_id"].as_str().unwrap().len(),
        32
    );
}

#[tokio::test]
async fn an_error_with_data_that_is_no_object_is_logged_and_left_as_it_is() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let reply = r#"{"error":{"code":-32602,"data":"text"}}"#;
    let app = Router::new()
        .route(
            "/mcp",
            post(move || async move { ([("content-type", "application/json")], reply) }),
        )
        .layer(from_fn(trace_json_rpc_errors));

    let request = Request::post("/mcp").body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();

    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"]["data"]["value"], "text");
    assert!(body["error"]["data"]["trace_id"].is_string());
    assert!(
        logs.contents().contains("trace_code="),
        "{}",
        logs.contents()
    );
}
