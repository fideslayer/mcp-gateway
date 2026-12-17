use std::sync::Arc;

use axum::http::StatusCode;

use super::{
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{fake_auth0, revoke_request},
};

#[tokio::test]
async fn rejects_a_revocation_without_token() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, revoke_request("token_type_hint=refresh_token")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_an_empty_token() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, revoke_request("token=")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_duplicate_token_fields() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=first&token=second")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(seen.lock().unwrap().is_none());
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
