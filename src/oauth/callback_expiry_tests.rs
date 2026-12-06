use std::{sync::Arc, time::Duration};

use axum::http::StatusCode;

use super::oauth_request_test_support::get;
use super::oauth_test_state::oauth_test_state;
use super::pending_authorization_store::{PendingAuthorization, PendingAuthorizationStore};

#[tokio::test]
async fn rejects_an_expired_state() {
    let mut state = oauth_test_state("https://mcp.example", None);
    let expired = PendingAuthorizationStore::with_ttl(Duration::ZERO);
    expired.insert(
        "gw".into(),
        PendingAuthorization {
            client_redirect_uri: "http://localhost:51234/callback".into(),
            client_state: None,
        },
    );
    Arc::make_mut(&mut state).oauth_pending = expired;

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
