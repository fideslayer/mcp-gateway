use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::{gateway_routes::gateway_routes, main_tests::test_state};

#[tokio::test]
async fn every_route_says_which_method_it_accepts() {
    for (method, path, accepted) in [
        ("POST", "/health", "GET and HEAD"),
        (
            "POST",
            "/.well-known/oauth-protected-resource",
            "GET and HEAD",
        ),
        ("POST", "/oauth/authorize", "GET and HEAD"),
        ("GET", "/register", "POST"),
        ("GET", "/oauth/token", "POST"),
        ("GET", "/oauth/revoke", "POST"),
    ] {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .body(Body::empty())
            .unwrap();

        let response = gateway_routes()
            .with_state(test_state())
            .oneshot(request)
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED, "{path}");
        let body = axum::body::to_bytes(response.into_body(), 1024)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            body["message"],
            format!("This address accepts only {accepted} requests."),
            "{path}"
        );
    }
}
