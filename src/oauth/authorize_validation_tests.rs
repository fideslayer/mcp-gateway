use axum::http::StatusCode;

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, get};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn rejects_a_response_type_other_than_code() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(&state, &authorize_uri(&[("response_type", "token")])).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_a_missing_or_empty_code_challenge() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let missing = get(
        &state,
        "/oauth/authorize?client_id=shared-public-client&redirect_uri=http%3A%2F%2Flocalhost%3A51234%2Fcallback&response_type=code&code_challenge_method=S256",
    )
    .await;
    let empty = get(&state, &authorize_uri(&[("code_challenge", "")])).await;

    assert_eq!(missing.status(), StatusCode::BAD_REQUEST);
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
}
