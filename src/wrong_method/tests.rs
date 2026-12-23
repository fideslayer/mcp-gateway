use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use tower::ServiceExt;

use super::explain_wrong_methods;
use crate::{gateway_routes::gateway_routes, main_tests::test_state, mcp::mcp_routes};

fn app() -> Router {
    let state = test_state();
    explain_wrong_methods(
        gateway_routes()
            .merge(mcp_routes(state.clone(), vec!["localhost".into()], vec![]))
            .with_state(state),
    )
}

async fn send(method: &str, path: &str, accept: &str) -> (StatusCode, bool, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, "localhost")
        .header(header::ACCEPT, accept)
        .body(Body::empty())
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    let status = response.status();
    let has_allow = response.headers().contains_key(header::ALLOW);
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    (status, has_allow, String::from_utf8(body.into()).unwrap())
}

#[tokio::test]
async fn every_wrong_method_gets_a_message_and_a_trace_code() {
    for (method, path) in [
        ("POST", "/favicon.ico"),
        ("POST", "/health"),
        ("GET", "/register"),
        ("PUT", "/mcp"),
    ] {
        let (status, has_allow, body) = send(method, path, "application/json").await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{path}");
        assert!(has_allow, "{path}");
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(
            body["error"].as_str().unwrap().contains("does not take"),
            "{path}"
        );
        assert_eq!(body["trace_id"].as_str().unwrap().len(), 32, "{path}");
    }
}

#[tokio::test]
async fn a_browser_gets_a_page_that_writes_to_the_console() {
    let (status, _, body) = send("GET", "/register", "text/html").await;

    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(
        body.contains("This page cannot be opened directly."),
        "{body}"
    );
    assert!(body.contains("console.error("));
    assert!(!body.contains("{trace_id}"));
}

#[tokio::test]
async fn sign_in_routes_still_answer_a_preflight_request() {
    let request = Request::options("/register")
        .header(header::ORIGIN, "https://client.example")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
}

#[tokio::test]
async fn a_browser_client_can_still_read_the_reply() {
    let request = Request::get("/register")
        .header(header::ORIGIN, "https://client.example")
        .body(Body::empty())
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
}
