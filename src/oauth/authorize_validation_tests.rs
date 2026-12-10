use axum::http::StatusCode;

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, get, location_query};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn redirects_an_unsupported_response_type_back_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[("response_type", "token")])).await;

    assert_eq!(response.status(), StatusCode::FOUND);
    let query = location_query(&response);
    assert_eq!(query["error"], "unsupported_response_type");
    assert_eq!(query["state"], "client-state");
    assert!(!query.contains_key("code"));
}

#[tokio::test]
async fn redirects_a_missing_or_empty_code_challenge_back_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let missing = get(
        &state,
        "/oauth/authorize?client_id=shared-public-client&redirect_uri=http%3A%2F%2Flocalhost%3A51234%2Fcallback&response_type=code&code_challenge_method=S256",
    )
    .await;
    let empty = get(&state, &authorize_uri(&[("code_challenge", "")])).await;

    assert_eq!(missing.status(), StatusCode::FOUND);
    assert_eq!(location_query(&missing)["error"], "invalid_request");
    assert_eq!(empty.status(), StatusCode::FOUND);
    assert_eq!(location_query(&empty)["error"], "invalid_request");
}
