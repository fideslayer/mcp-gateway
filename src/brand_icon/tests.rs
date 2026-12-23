use axum::{
    body::Body,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use tower::ServiceExt;

use crate::{gateway_routes::gateway_routes, main_tests::test_state};

#[tokio::test]
async fn serves_the_icons_with_their_content_types() {
    for (path, content_type) in [
        ("/", "text/html; charset=utf-8"),
        ("/favicon.ico", "image/x-icon"),
        ("/favicon.svg", "image/svg+xml"),
        ("/apple-touch-icon.png", "image/png"),
    ] {
        let request = Request::get(path).body(Body::empty()).unwrap();

        let response = gateway_routes()
            .with_state(test_state())
            .oneshot(request)
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(response.headers()[CONTENT_TYPE], content_type, "{path}");
    }
}

#[tokio::test]
async fn a_wrong_method_says_what_happened() {
    let request = Request::post("/favicon.ico").body(Body::empty()).unwrap();

    let response = gateway_routes()
        .with_state(test_state())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(response.headers().contains_key("allow"));
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"], "method_not_allowed");
    assert_eq!(
        body["message"],
        "This address accepts only GET and HEAD requests."
    );
    assert!(body.get("trace_code").is_none());
}

#[tokio::test]
async fn sign_in_routes_still_answer_a_preflight_request() {
    let request = Request::options("/register")
        .header("origin", "https://client.example")
        .header("access-control-request-method", "POST")
        .body(Body::empty())
        .unwrap();

    let response = gateway_routes()
        .with_state(test_state())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["access-control-allow-origin"], "*");
}
