use std::sync::Arc;

use axum::{
    http::{StatusCode, header::LOCATION},
    response::Response,
};

use super::approval_token::{ApprovalRequest, open, seal};
use super::approve_test_support::{approve, start};
use super::oauth_request_test_support::{CLIENT_ID, body_text, location_query};
use super::oauth_test_state::oauth_test_state;

async fn assert_expired_page(response: Response) {
    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(
        response.headers()[LOCATION],
        "https://approval.example/oauth/mcp/authorize?error=request_expired"
    );
}

#[tokio::test]
async fn without_an_approval_page_the_gateway_shows_its_own_expired_page() {
    let mut state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;
    Arc::get_mut(&mut state).unwrap().config.approval_page_url = None;

    let response = approve(
        &state,
        &format!("approval={token}0&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response.headers().get(LOCATION).is_none());
    assert!(body_text(response).await.contains("This request expired"));
}

#[tokio::test]
async fn a_missing_binding_cookie_gets_the_expired_page() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, _cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        None,
    )
    .await;

    assert_expired_page(response).await;
}

#[tokio::test]
async fn another_browsers_binding_cookie_is_rejected() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, _cookie) = start(&state, &[]).await;
    let other = "mcp_approval_binding=someone-else";

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(other),
    )
    .await;

    assert_expired_page(response).await;
}

#[tokio::test]
async fn a_tampered_token_gets_the_expired_page() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}0&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert_expired_page(response).await;
}

#[tokio::test]
async fn a_missing_token_gets_the_expired_page() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (_token, cookie) = start(&state, &[]).await;

    let response = approve(&state, "decision=approve&preset=limited", Some(&cookie)).await;

    assert_expired_page(response).await;
}

#[tokio::test]
async fn an_unknown_preset_returns_invalid_request_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=admin"),
        Some(&cookie),
    )
    .await;

    assert_eq!(location_query(&response)["error"], "invalid_request");
}
#[test]
fn a_sealed_token_stops_opening_at_its_expiry() {
    let request = ApprovalRequest {
        client_redirect_uri: "http://localhost:51234/callback".into(),
        client_state: None,
        code_challenge: "challenge".into(),
        binding: "binding".into(),
        expires_at: 100,
    };
    let token = seal("secret", &request).unwrap();

    assert!(open("secret", &token, 99).is_some());
    assert!(open("secret", &token, 100).is_none());
}
