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
async fn answers_any_method_with_the_file() {
    let request = Request::post("/favicon.ico").body(Body::empty()).unwrap();

    let response = gateway_routes()
        .with_state(test_state())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
