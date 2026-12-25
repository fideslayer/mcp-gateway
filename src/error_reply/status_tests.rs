use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    middleware::from_fn_with_state,
    routing::get,
};
use serde_json::Value;
use tower::ServiceExt;

use super::explain_refusals;
use crate::auth::{McpBearerTokenValidator, authenticate_mcp_request};
use crate::main_tests::test_state;

async fn reply(app: Router, accept: &str) -> (StatusCode, http::HeaderMap, String) {
    let request = Request::get("/mcp").header(header::ACCEPT, accept);
    let response = explain_refusals(app)
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, 8192).await.unwrap();
    (
        parts.status,
        parts.headers,
        String::from_utf8(body.into()).unwrap(),
    )
}

fn signed_out_app() -> Router {
    let state = test_state();
    let validator = McpBearerTokenValidator::from_config(&state.config, state.client.clone());
    Router::new()
        .route("/mcp", get(|| async { "ok" }))
        .layer(from_fn_with_state(
            Arc::new(validator),
            authenticate_mcp_request,
        ))
}

#[tokio::test]
async fn a_401_is_explained_and_keeps_its_challenge() {
    let (status, headers, body) = reply(signed_out_app(), "application/json").await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let challenge = headers[header::WWW_AUTHENTICATE].to_str().unwrap();
    assert!(challenge.starts_with("Bearer resource_metadata="));
    let body: Value = serde_json::from_str(&body).unwrap();
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("Sign-in is needed.")
    );
    assert_eq!(body["trace_id"].as_str().unwrap().len(), 32);
}

#[tokio::test]
async fn plain_text_errors_get_a_message_for_their_status() {
    for (status, text) in [
        (400, "could not read this request"),
        (403, "host or origin"),
        (406, "format asked for"),
        (415, "content type"),
        (422, "could not take this request"),
        (500, "our side"),
        (503, "our side"),
    ] {
        let status = StatusCode::from_u16(status).unwrap();
        let handler = move || async move { (status, "library text") };
        let app = Router::new().route("/mcp", get(handler));

        let (got, _, body) = reply(app, "application/json").await;

        assert_eq!(got, status);
        let body: Value = serde_json::from_str(&body).unwrap();
        let error = body["error"].as_str().unwrap();
        assert!(error.contains(text), "{status}: {error}");
        assert!(body["trace_id"].is_string());
    }
}

#[tokio::test]
async fn an_html_error_page_is_passed_on_unchanged() {
    let page = || async { (StatusCode::BAD_REQUEST, axum::response::Html("<p>own</p>")) };
    let app = Router::new().route("/mcp", get(page));

    let (_, _, body) = reply(app, "text/html").await;

    assert_eq!(body, "<p>own</p>");
}
