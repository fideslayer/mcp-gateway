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

use super::{MAX_REQUEST_BODY_BYTES, reject_malformed_json_rpc};
use crate::error_reply::explain_refusals;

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
    assert!(reply["error"].as_str().unwrap().contains("too large"));
    assert_eq!(reply["trace_id"].as_str().unwrap().len(), 32);
}
