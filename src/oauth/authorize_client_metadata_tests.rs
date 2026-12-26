use axum::http::StatusCode;

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, get};
use super::oauth_test_state::oauth_test_state;

#[tokio::test]
async fn rejects_a_metadata_url_on_a_non_public_host_without_redirecting() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    for client_id in [
        "https://localhost/client.json",
        "https://127.0.0.1/client.json",
    ] {
        let response = get(&state, &authorize_uri(&[("client_id", client_id)])).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{client_id}");
        assert!(response.headers().get("location").is_none(), "{client_id}");
    }
}
