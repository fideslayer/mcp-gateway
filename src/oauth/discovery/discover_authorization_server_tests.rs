use std::{
    sync::Arc,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use axum::http::StatusCode;

use super::discover_authorization_server::{discover, discover_for_revocation};
use super::fake_idp_test_support::{fake_idp, openid_configuration};
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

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
async fn a_failed_discovery_is_not_retried_for_revocation_within_the_retry_delay() {
    let idp = fake_idp(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::new())).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover_for_revocation(&state).await, None);
    assert_eq!(discover_for_revocation(&state).await, None);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_failed_discovery_is_retried_for_revocation_after_the_retry_delay() {
    let idp = fake_idp(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::new())).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover_for_revocation(&state).await, None);
    // Age the recorded failure past the 60 second delay instead of sleeping.
    let aged = Instant::now().checked_sub(Duration::from_secs(61)).unwrap();
    *state.oauth_discovery_failed_at.lock().await = Some(aged);
    assert_eq!(discover_for_revocation(&state).await, None);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_failed_discovery_is_not_held_off_for_authorize_and_token() {
    let idp = fake_idp(|_| (StatusCode::INTERNAL_SERVER_ERROR, String::new())).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover(&state).await, None);
    assert_eq!(discover(&state).await, None);
    assert_eq!(idp.discovery_hits.load(Ordering::SeqCst), 2);
}

/// The document of an on-prem identity provider that advertises remote plain-HTTP endpoints.
fn remote_plain_http_configuration(_base: &str) -> (StatusCode, String) {
    (
        StatusCode::OK,
        r#"{"authorization_endpoint":"http://keycloak.internal/auth","token_endpoint":"http://keycloak.internal/token"}"#.into(),
    )
}

#[tokio::test]
async fn a_remote_plain_http_discovery_is_rejected_without_the_flag() {
    let idp = fake_idp(remote_plain_http_configuration).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());

    assert_eq!(discover(&state).await, None);
}

#[tokio::test]
async fn a_remote_plain_http_discovery_is_accepted_with_the_flag_and_an_http_issuer() {
    let idp = fake_idp(remote_plain_http_configuration).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, idp.base.clone());
    Arc::make_mut(&mut state)
        .config
        .allow_insecure_authorization_server = true;

    let discovered = discover(&state).await.unwrap();
    assert_eq!(
        discovered.authorization_endpoint,
        "http://keycloak.internal/auth"
    );
    assert_eq!(discovered.token_endpoint, "http://keycloak.internal/token");
}
