use std::sync::{Arc, OnceLock};

use axum::http::StatusCode;

use super::{
    discovery::discover_authorization_server::DiscoveredEndpoints,
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{fake_auth0, revoke_request},
};

/// An issuer that refuses connections, so a request to it would fail the test.
const UNREACHABLE_ISSUER: &str = "http://127.0.0.1:1/";

#[tokio::test]
async fn the_revocation_override_is_used_without_contacting_the_issuer() {
    let (revoke_url, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = UNREACHABLE_ISSUER.into();
    Arc::make_mut(&mut state).config.oauth_revocation_url =
        Some(format!("{revoke_url}oauth/revoke"));

    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(seen.lock().unwrap().is_some());
}

#[tokio::test]
async fn the_discovered_revocation_endpoint_is_used_when_no_override_is_set() {
    let (revoke_url, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let state_mut = Arc::make_mut(&mut state);
    state_mut.config.authorization_server = UNREACHABLE_ISSUER.into();
    state_mut.oauth_discovery = OnceLock::from(DiscoveredEndpoints {
        authorization_endpoint: "https://idp.example/authorize".into(),
        token_endpoint: "https://idp.example/token".into(),
        revocation_endpoint: Some(format!("{revoke_url}oauth/revoke")),
    });

    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(seen.lock().unwrap().is_some());
}
