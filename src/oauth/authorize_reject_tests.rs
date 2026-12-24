use axum::http::StatusCode;

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, body_text, get, location_query};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn rejects_a_wrong_client_id_without_redirecting() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[("client_id", "other")])).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response.headers().get("location").is_none());
}

#[tokio::test]
async fn rejects_a_non_loopback_redirect_without_redirecting() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(
        &state,
        &authorize_uri(&[("redirect_uri", "https://evil.example/cb")]),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response.headers().get("location").is_none());
}

#[tokio::test]
async fn rejects_claude_look_alike_redirects_without_redirecting() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    for uri in [
        "https://claude.ai.evil.example/api/mcp/auth_callback",
        "https://claude.ai/api/mcp/auth_callback?x=1",
        "http://claude.ai/api/mcp/auth_callback",
    ] {
        let response = get(&state, &authorize_uri(&[("redirect_uri", uri)])).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{uri}");
        assert!(response.headers().get("location").is_none(), "{uri}");
    }
}

#[tokio::test]
async fn redirects_a_missing_code_challenge_method_back_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(
        &state,
        "/oauth/authorize?client_id=shared-public-client&redirect_uri=http%3A%2F%2Flocalhost%3A51234%2Fcallback&response_type=code&code_challenge=x",
    )
    .await;

    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(location_query(&response)["error"], "invalid_request");
}

#[tokio::test]
async fn redirects_a_plain_code_challenge_method_back_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(
        &state,
        &authorize_uri(&[("code_challenge_method", "plain")]),
    )
    .await;

    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(location_query(&response)["error"], "invalid_request");
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = get(&state, &authorize_uri(&[])).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body["error"], "oauth_not_configured");
}

#[tokio::test]
async fn answers_503_when_the_approval_page_is_not_configured() {
    let mut state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    std::sync::Arc::make_mut(&mut state)
        .config
        .approval_page_url = None;
    let response = get(&state, &authorize_uri(&[])).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(body["error"], "oauth_not_configured");
}
