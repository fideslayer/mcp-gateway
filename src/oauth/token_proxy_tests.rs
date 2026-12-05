use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use super::oauth_request_test_support::send;
use super::oauth_test_state::oauth_test_state;

fn token_request(body: &'static str) -> Request<Body> {
    Request::post("/oauth/token")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn rejects_a_token_request_without_grant_type() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, token_request("code=auth-code")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = send(&state, token_request("grant_type=authorization_code")).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
