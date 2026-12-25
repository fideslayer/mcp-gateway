use axum::http::{HeaderMap, StatusCode, header::SET_COOKIE};

use super::approval_token::open;
use super::oauth_request_test_support::{
    CLIENT_ID, CLIENT_REDIRECT, authorize_uri, get, location, location_query,
};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn redirects_to_the_approval_page_with_a_sealed_request() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[])).await;

    assert_eq!(response.status(), StatusCode::FOUND);
    let target = location(response.headers());
    assert!(
        target
            .as_str()
            .starts_with("https://approval.example/oauth/mcp/authorize?")
    );
    let query = location_query(&response);
    assert_eq!(query["redirect_uri"], CLIENT_REDIRECT);
    assert!(!target.as_str().contains("issuer.example"));
}

#[tokio::test]
async fn seals_the_client_challenge_and_sets_a_binding_cookie_the_token_matches() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[("state", "client-state")])).await;

    let token = location_query(&response)["approval"].clone();
    let sealed = open("test-secret", &token, 0).unwrap();
    assert_eq!(sealed.code_challenge, "client-challenge");
    assert_eq!(sealed.client_redirect_uri, CLIENT_REDIRECT);
    assert_eq!(sealed.client_state.as_deref(), Some("client-state"));
    let cookie = set_cookie(response.headers());
    assert!(cookie.starts_with(&format!("mcp_approval_binding={}; ", sealed.binding)));
    assert!(
        cookie.contains("HttpOnly")
            && cookie.contains("SameSite=Lax")
            && cookie.contains("Path=/oauth")
            && cookie.contains("Secure")
            && cookie.contains("Max-Age=600")
    );
}

#[tokio::test]
async fn does_not_store_anything_before_approval() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[])).await;

    assert!(!location_query(&response).contains_key("state"));
    assert!(state.oauth_pending.take("anything").is_none());
}

fn set_cookie(headers: &HeaderMap) -> String {
    headers[SET_COOKIE].to_str().unwrap().to_owned()
}

#[tokio::test]
async fn redirects_the_claude_connector_callbacks_to_the_approval_page() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    for uri in [
        "https://claude.ai/api/mcp/auth_callback",
        "https://claude.com/api/mcp/auth_callback",
    ] {
        let response = get(&state, &authorize_uri(&[("redirect_uri", uri)])).await;

        assert_eq!(
            response.status(),
            StatusCode::FOUND,
            "{uri} should redirect"
        );
        let token = location_query(&response)["approval"].clone();
        let sealed = open("test-secret", &token, 0).unwrap();
        assert_eq!(sealed.client_redirect_uri, uri);
    }
}
