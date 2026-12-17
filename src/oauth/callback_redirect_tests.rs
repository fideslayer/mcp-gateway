use axum::http::StatusCode;

use super::oauth_request_test_support::{get, location, location_query};
use super::oauth_test_state::oauth_test_state;
use super::pending_authorization_store::PendingAuthorization;

fn pending(client_state: Option<&str>) -> PendingAuthorization {
    PendingAuthorization {
        client_redirect_uri: "http://localhost:51234/callback".into(),
        client_state: client_state.map(str::to_owned),
    }
}

#[tokio::test]
async fn forwards_the_code_and_client_state_to_the_loopback_uri() {
    let state = oauth_test_state("https://mcp.example", None);
    state
        .oauth_pending
        .insert("gw".into(), pending(Some("client-state")));

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert_eq!(response.status(), StatusCode::FOUND);
    let query = location_query(&response);
    assert_eq!(query["code"], "auth-code");
    assert_eq!(query["state"], "client-state");
    assert!(!query.contains_key("error"));
}

#[tokio::test]
async fn forwards_the_code_and_client_state_to_the_claude_callback() {
    let state = oauth_test_state("https://mcp.example", None);
    state.oauth_pending.insert(
        "gw".into(),
        PendingAuthorization {
            client_redirect_uri: "https://claude.ai/api/mcp/auth_callback".into(),
            client_state: Some("client-state".into()),
        },
    );

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert_eq!(response.status(), StatusCode::FOUND);
    let target = location(response.headers());
    assert_eq!(target.origin().ascii_serialization(), "https://claude.ai");
    assert_eq!(target.path(), "/api/mcp/auth_callback");
    let query = location_query(&response);
    assert_eq!(query["code"], "auth-code");
    assert_eq!(query["state"], "client-state");
}

#[tokio::test]
async fn omits_state_when_the_client_sent_none() {
    let state = oauth_test_state("https://mcp.example", None);
    state.oauth_pending.insert("gw".into(), pending(None));

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert!(!location_query(&response).contains_key("state"));
}

#[tokio::test]
async fn forwards_an_auth0_error_to_the_client() {
    let state = oauth_test_state("https://mcp.example", None);
    state
        .oauth_pending
        .insert("gw".into(), pending(Some("client-state")));

    let response = get(
        &state,
        "/oauth/callback?error=access_denied&error_description=no&state=gw",
    )
    .await;

    let query = location_query(&response);
    assert_eq!(query["error"], "access_denied");
    assert_eq!(query["error_description"], "no");
    assert_eq!(query["state"], "client-state");
    assert!(!query.contains_key("code"));
}

#[tokio::test]
async fn rejects_a_reused_state() {
    let state = oauth_test_state("https://mcp.example", None);
    state.oauth_pending.insert("gw".into(), pending(None));
    get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_an_unknown_state() {
    let state = oauth_test_state("https://mcp.example", None);

    let response = get(&state, "/oauth/callback?code=auth-code&state=nope").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
