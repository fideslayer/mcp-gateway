use std::collections::HashMap;

use axum::http::StatusCode;

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, get, location, location_query};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn redirects_to_auth0_with_the_gateway_callback_and_client_challenge() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[])).await;

    assert_eq!(response.status(), StatusCode::FOUND);
    let target = location(response.headers());
    assert!(
        target
            .as_str()
            .starts_with("https://issuer.example/authorize?")
    );
    let query: HashMap<_, _> = target.query_pairs().into_owned().collect();
    assert_eq!(query["client_id"], CLIENT_ID);
    assert_eq!(query["redirect_uri"], "https://mcp.example/oauth/callback");
    assert_eq!(query["code_challenge"], "client-challenge");
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(query["audience"], "https://mcp.example");
    assert_eq!(query["response_type"], "code");
    assert_eq!(
        query["scope"],
        "openid profile email offline_access fideslayer:read fideslayer:write"
    );
    assert_ne!(query["state"], "client-state");
    assert_eq!(query["state"].len(), 43);
}

#[tokio::test]
async fn stores_the_client_state_and_redirect_under_the_gateway_state() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[])).await;

    let gateway_state = location_query(&response)["state"].clone();
    let pending = state.oauth_pending.take(&gateway_state).unwrap();
    assert_eq!(
        pending.client_redirect_uri,
        super::oauth_request_test_support::CLIENT_REDIRECT
    );
    assert_eq!(pending.client_state.as_deref(), Some("client-state"));
}

#[tokio::test]
async fn passes_a_client_scope_through() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(
        &state,
        &authorize_uri(&[("scope", "openid fideslayer:read")]),
    )
    .await;

    assert_eq!(location_query(&response)["scope"], "openid fideslayer:read");
}
