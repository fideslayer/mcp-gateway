use std::io::{Read, Write};
use std::net::TcpStream;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    middleware::from_fn,
    routing::post,
};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::SdkTracerProvider;
use serde_json::Value;
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{MAX_REQUEST_BODY_BYTES, reject_malformed_json_rpc};
use crate::gateway_request_trace::trace_gateway_requests;

fn app() -> Router {
    Router::new()
        .route("/mcp", post(|| async { StatusCode::OK }))
        .layer(from_fn(reject_malformed_json_rpc))
}

async fn send(router: Router, body: Body) -> (StatusCode, Value) {
    let request = Request::post("/mcp").body(body).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn body_over_the_limit_is_refused_with_a_json_rpc_error() {
    let (status, body) = send(app(), Body::from(" ".repeat(MAX_REQUEST_BODY_BYTES + 1))).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body["jsonrpc"], "2.0");
    assert_eq!(body["id"], Value::Null);
    assert_eq!(body["error"]["code"], -32010);
    assert_eq!(
        body["error"]["message"],
        "request body is too large: the whole request is at most 4 MiB, so a file of about 3 MiB (base64 adds one third); send a smaller request"
    );
    assert!(body["error"].get("data").is_none(), "{body}");
}

#[tokio::test]
async fn body_of_exactly_the_limit_is_not_refused_by_the_guard() {
    let head = r#"{"jsonrpc":"2.0","id":1,"method":"ping","pad":""#;
    let tail = r#""}"#;
    let pad = "a".repeat(MAX_REQUEST_BODY_BYTES - head.len() - tail.len());
    let body = format!("{head}{pad}{tail}");
    assert_eq!(body.len(), MAX_REQUEST_BODY_BYTES);

    let (status, _) = send(app(), Body::from(body)).await;

    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn unreadable_chunked_body_is_refused_as_unreadable() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app()).await.unwrap() });
    let reply = tokio::task::spawn_blocking(move || {
        let mut stream = TcpStream::connect(address).unwrap();
        let request = "POST /mcp HTTP/1.1\r\nHost: test\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\nzz\r\n{}\r\n0\r\n\r\n";
        stream.write_all(request.as_bytes()).unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    })
    .await
    .unwrap();

    assert!(reply.starts_with("HTTP/1.1 400"), "{reply}");
    assert!(reply.contains(r#""code":-32011"#), "{reply}");
    assert!(reply.contains("the request body could not be read to its end"));
}

#[tokio::test]
async fn refusal_under_a_valid_trace_carries_the_trace_code() {
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);

    let (status, body) = send(trace_gateway_requests(app()), Body::from("{")).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let trace = body["error"]["data"]["trace_code"].as_str().unwrap();
    let message = body["error"]["message"].as_str().unwrap();
    let text = "Parse error: the request body is not valid JSON; send one JSON-RPC 2.0 message";
    assert_eq!(message, format!("{text}; trace code {trace}"));
}
