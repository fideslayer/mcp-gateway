use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
};

use super::{
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{fake_auth0, forwarded, revoke_request},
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

#[tokio::test]
async fn a_malformed_form_answers_400_invalid_request_json() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let request = Request::post("/oauth/revoke")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"token":"rt"}"#))
        .unwrap();

    let response = send(&state, request).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),
        serde_json::json!({ "error": "invalid_request" })
    );
}

#[tokio::test]
async fn rejects_a_repeated_token_type_hint_without_calling_upstream() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(
        &state,
        revoke_request("token=rt&token_type_hint=refresh_token&token_type_hint=access_token"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(seen.lock().unwrap().is_none());
}

#[tokio::test]
async fn forwards_an_access_token_hint() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    send(
        &state,
        revoke_request("token=at&token_type_hint=access_token"),
    )
    .await;

    assert_eq!(forwarded(&seen)["token_type_hint"], "access_token");
}
