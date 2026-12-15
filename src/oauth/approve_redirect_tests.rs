use axum::http::{StatusCode, header::SET_COOKIE};

use super::approve_test_support::{approve, auth0_query, start};
use super::oauth_request_test_support::{CLIENT_ID, CLIENT_REDIRECT, location, location_query};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn limited_approval_continues_to_auth0_with_read_scope_only() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FOUND);
    assert!(
        location(response.headers())
            .as_str()
            .starts_with("https://issuer.example/authorize?")
    );
    let query = auth0_query(response.headers());
    assert_eq!(
        query["scope"],
        "openid profile email offline_access fideslayer:read"
    );
    assert_eq!(query["code_challenge"], "client-challenge");
    assert_eq!(query["redirect_uri"], "https://mcp.example/oauth/callback");
    assert_eq!(query["client_id"], CLIENT_ID);
    assert!(
        response.headers()[SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
}

#[tokio::test]
async fn same_as_you_approval_adds_the_write_scope() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=same_as_you"),
        Some(&cookie),
    )
    .await;

    assert_eq!(
        auth0_query(response.headers())["scope"],
        "openid profile email offline_access fideslayer:read fideslayer:write"
    );
}

#[tokio::test]
async fn approval_keeps_the_client_state_under_a_fresh_gateway_state() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[("state", "client-state")]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    let gateway_state = auth0_query(response.headers())["state"].clone();
    assert_eq!(gateway_state.len(), 43);
    let pending = state.oauth_pending.take(&gateway_state).unwrap();
    assert_eq!(pending.client_redirect_uri, CLIENT_REDIRECT);
    assert_eq!(pending.client_state.as_deref(), Some("client-state"));
}

#[tokio::test]
async fn deny_returns_access_denied_to_the_loopback_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[("state", "client-state")]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=deny"),
        Some(&cookie),
    )
    .await;

    let query = location_query(&response);
    assert_eq!(query["error"], "access_denied");
    assert_eq!(query["state"], "client-state");
    assert!(
        location(response.headers())
            .as_str()
            .starts_with(CLIENT_REDIRECT)
    );
}
