use std::{
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use axum::http::StatusCode;

use super::discover_authorization_server::{
    DiscoveredEndpoints, discover, parse_openid_configuration,
};
use super::fake_idp_test_support::{fake_idp, openid_configuration};
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

#[test]
fn parses_both_endpoints_from_the_discovery_document() {
    let body = br#"{"issuer":"https://idp.example/","authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token"}"#;

    assert_eq!(
        parse_openid_configuration(body),
        Some(DiscoveredEndpoints {
            authorization_endpoint: "https://idp.example/authorize".into(),
            token_endpoint: "https://idp.example/oauth/token".into(),
            revocation_endpoint: None,
        })
    );
}

#[test]
fn reads_the_revocation_endpoint_when_the_document_has_one() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"https://idp.example/oauth/revoke"}"#;

    assert_eq!(
        parse_openid_configuration(body)
            .unwrap()
            .revocation_endpoint,
        Some("https://idp.example/oauth/revoke".into())
    );
}

#[test]
fn ignores_a_relative_revocation_endpoint() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"/revoke"}"#;

    let found = parse_openid_configuration(body).unwrap();
    assert_eq!(found.revocation_endpoint, None);
}

#[test]
fn rejects_a_document_missing_an_endpoint_or_with_a_relative_one() {
    let missing_token = br#"{"authorization_endpoint":"https://idp.example/authorize"}"#;
    let relative =
        br#"{"authorization_endpoint":"/authorize","token_endpoint":"https://idp.example/t"}"#;

    assert_eq!(parse_openid_configuration(missing_token), None);
    assert_eq!(parse_openid_configuration(relative), None);
    assert_eq!(parse_openid_configuration(b"not json"), None);
}

#[tokio::test]
async fn a_successful_discovery_is_fetched_once_and_cached() {
    let idp = fake_idp(openid_configuration).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    let first = discover(&state).await.unwrap();
    let second = discover(&state).await.unwrap();

    assert_eq!(
        first.authorization_endpoint,
        format!("{}/idp-authorize", idp.base)
    );
    assert_eq!(first, second);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_failed_discovery_is_not_retried_within_the_retry_delay() {
    let idp = fake_idp(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::new())).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover(&state).await, None);
    assert_eq!(discover(&state).await, None);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_failed_discovery_is_retried_after_the_retry_delay() {
    let idp = fake_idp(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::new())).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover(&state).await, None);
    // Age the recorded failure past the 60 second delay instead of sleeping.
    let aged = Instant::now().checked_sub(Duration::from_secs(61)).unwrap();
    *state.oauth_discovery_failed_at.lock().unwrap() = Some(aged);
    assert_eq!(discover(&state).await, None);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 2);
}
