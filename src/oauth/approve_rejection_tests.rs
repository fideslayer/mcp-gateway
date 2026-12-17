use super::approval_token::{ApprovalRequest, open, seal};
use super::approve_test_support::{approve, start};
use super::oauth_request_test_support::{CLIENT_ID, location_query};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn an_unknown_preset_returns_invalid_request_to_the_client() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let (token, cookie) = start(&state, &[]).await;

    let response = approve(
        &state,
        &format!("approval={token}&decision=approve&preset=admin"),
        Some(&cookie),
    )
    .await;

    assert_eq!(location_query(&response)["error"], "invalid_request");
}

#[test]
fn a_sealed_token_stops_opening_at_its_expiry() {
    let request = ApprovalRequest {
        client_redirect_uri: "http://localhost:51234/callback".into(),
        client_state: None,
        code_challenge: "challenge".into(),
        binding: "binding".into(),
        expires_at: 100,
    };
    let token = seal("secret", &request).unwrap();

    assert!(open("secret", &token, 99).is_some());
    assert!(open("secret", &token, 100).is_none());
}
