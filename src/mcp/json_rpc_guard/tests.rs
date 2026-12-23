use axum::{
    Router,
    body::{Body, Bytes},
    http::{Request, StatusCode},
    middleware::from_fn,
    response::Response,
    routing::post,
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use super::{MAX_REQUEST_BODY_BYTES, reject_malformed_json_rpc};

fn app() -> Router {
    Router::new()
        .route("/mcp", post(|| async { StatusCode::OK }))
        .layer(from_fn(reject_malformed_json_rpc))
}

fn post_body(body: Body) -> Request<Body> {
    Request::post("/mcp")
        .header("content-type", "application/json")
        .body(body)
        .unwrap()
}

async fn send(body: Body) -> Response {
    app().oneshot(post_body(body)).await.unwrap()
}

async fn json_body(response: Response) -> Value {
    let bytes: Bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn body_over_the_limit_is_refused_with_a_json_rpc_error() {
    let response = send(Body::from(" ".repeat(MAX_REQUEST_BODY_BYTES + 1))).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let body = json_body(response).await;
    assert_eq!(body["jsonrpc"], "2.0");
    assert_eq!(body["id"], Value::Null);
    assert_eq!(body["error"]["code"], -32010);
    let message = body["error"]["message"].as_str().unwrap();
    assert_eq!(
        message,
        "request body is larger than the 4 MiB limit for the whole request; send a smaller request; base64 file content is about one third larger than the file"
    );
}

#[tokio::test]
async fn body_stream_error_is_refused_as_unreadable() {
    let stream = futures_util::stream::iter(vec![Err::<Bytes, _>(std::io::Error::other(
        "connection reset",
    ))]);
    let response = send(Body::from_stream(stream)).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = json_body(response).await;
    assert_eq!(body["id"], Value::Null);
    assert_eq!(body["error"]["code"], -32011);
    assert_eq!(
        body["error"]["message"],
        "the request body could not be read; send the request again"
    );
}

#[tokio::test]
async fn body_of_exactly_the_limit_is_not_refused_by_the_guard() {
    let head = r#"{"jsonrpc":"2.0","id":1,"method":"ping","pad":""#;
    let tail = r#""}"#;
    let pad = "a".repeat(MAX_REQUEST_BODY_BYTES - head.len() - tail.len());
    let body = format!("{head}{pad}{tail}");
    assert_eq!(body.len(), MAX_REQUEST_BODY_BYTES);

    let response = send(Body::from(body)).await;

    assert_eq!(response.status(), StatusCode::OK);
}
