use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::Value;
use tower::ServiceExt;

use super::tests::app;

async fn send(method: &str, path: &str, accept: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::ACCEPT, accept)
        .body(Body::empty())
        .unwrap();
    let response = app().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 8192).await.unwrap();
    (status, String::from_utf8(body.into()).unwrap())
}

#[tokio::test]
async fn an_oauth_error_keeps_its_code_and_says_what_to_do() {
    for (method, path) in [
        ("POST", "/register"),
        ("GET", "/oauth/authorize"),
        ("GET", "/oauth/approve"),
    ] {
        let (status, body) = send(method, path, "application/json").await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        let body: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(body["error"], "oauth_not_configured", "{path}");
        assert!(body["error_description"].is_string(), "{path}");
        assert_eq!(body["trace_id"].as_str().unwrap().len(), 32, "{path}");
    }
}

#[tokio::test]
async fn a_browser_gets_the_error_page_for_an_oauth_error() {
    for path in ["/oauth/authorize", "/oauth/approve"] {
        let (status, body) = send("GET", path, "text/html").await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        assert!(
            body.contains("Sign-in is not set up on our side."),
            "{body}"
        );
        assert!(body.contains("console.error("), "{path}");
        assert!(body.contains("Trace code: <code>"), "{path}");
    }
}

#[tokio::test]
async fn a_token_request_that_is_not_a_form_gets_invalid_request() {
    let (status, body) = send("POST", "/oauth/token", "application/json").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(body["error"], "invalid_request");
    let description = body["error_description"].as_str().unwrap();
    assert!(
        description.contains("x-www-form-urlencoded"),
        "{description}"
    );
    assert!(body["trace_id"].is_string());
}

#[tokio::test]
async fn an_oversize_token_form_is_reported_as_too_large() {
    let request = Request::post("/oauth/token")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(vec![b'a'; 3 * 1024 * 1024]))
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let body = to_bytes(response.into_body(), 8192).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"], "invalid_request");
    let description = body["error_description"].as_str().unwrap();
    assert!(description.contains("too large"), "{description}");
}

#[tokio::test]
async fn an_oversize_revoke_form_is_reported_as_too_large() {
    let request = Request::post("/oauth/revoke")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(vec![b'a'; 3 * 1024 * 1024]))
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let body = to_bytes(response.into_body(), 8192).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"], "invalid_request");
}
