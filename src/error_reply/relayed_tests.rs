use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::IntoResponse,
    routing::post,
};
use tower::ServiceExt;

use super::{Relayed, explain_refusals};

#[tokio::test]
async fn a_relayed_reply_is_passed_on_unchanged() {
    let relayed = || async {
        let mut reply = (StatusCode::METHOD_NOT_ALLOWED, "upstream says no").into_response();
        reply.extensions_mut().insert(Relayed);
        reply
    };
    let app = explain_refusals(Router::new().route("/relay", post(relayed)));

    let response = app
        .oneshot(Request::post("/relay").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert_eq!(body, "upstream says no");
}

#[tokio::test]
async fn a_json_rpc_error_reply_is_passed_on_unchanged() {
    let error = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}"#;
    let reply = move || async move {
        let json = [(header::CONTENT_TYPE, "application/json")];
        (StatusCode::NOT_FOUND, json, error)
    };
    let app = explain_refusals(Router::new().route("/mcp", post(reply)));

    let response = app
        .oneshot(Request::post("/mcp").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert_eq!(body, error);
}
