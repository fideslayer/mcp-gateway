use axum::http::StatusCode;
use std::sync::Arc;

use super::approve_test_support::{approve, auth0_query, start};
use super::discovery::fake_idp_test_support::{fake_idp, openid_configuration};
use super::oauth_request_test_support::{CLIENT_ID, location};
use super::oauth_test_state::{oauth_test_state, use_issuer};

#[tokio::test]
async fn sends_the_audience_by_default() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert_eq!(
        auth0_query(response.headers())["audience"],
        "https://mcp.example"
    );
}

#[tokio::test]
async fn omits_the_audience_when_disabled() {
    let mut state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    Arc::make_mut(&mut state).config.oauth_send_audience = false;
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FOUND);
    assert!(!auth0_query(response.headers()).contains_key("audience"));
    assert_eq!(auth0_query(response.headers())["client_id"], CLIENT_ID);
}

#[tokio::test]
async fn redirects_to_the_discovered_authorization_endpoint() {
    let idp = fake_idp(openid_configuration).await;
    let mut state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    use_issuer(&mut state, idp.base.clone());
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert!(
        location(response.headers())
            .as_str()
            .starts_with(&format!("{}/idp-authorize?", idp.base))
    );
}

#[tokio::test]
async fn an_override_redirects_without_contacting_the_issuer() {
    let mut state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    use_issuer(&mut state, "https://unreachable.invalid/");
    let overridden = Arc::make_mut(&mut state);
    overridden.config.oauth_authorize_url = Some("https://override.example/authorize".into());
    overridden.config.oauth_token_url = Some("https://override.example/token".into());
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=limited"),
        Some(&cookie),
    )
    .await;

    assert!(
        location(response.headers())
            .as_str()
            .starts_with("https://override.example/authorize?")
    );
    assert!(state.oauth_discovery.get().is_none());
}
