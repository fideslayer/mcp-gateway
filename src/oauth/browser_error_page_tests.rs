use axum::http::{StatusCode, header::CONTENT_TYPE};

use super::oauth_request_test_support::{CLIENT_ID, authorize_uri, body_text, get};
use super::oauth_test_state::oauth_test_state;
use super::pending_authorization_store::PendingAuthorization;

#[tokio::test]
async fn invalid_redirect_uri_gets_the_error_page_not_a_redirect() {
    let state = oauth_test_state("https://mcp.example", Some(CLIENT_ID));
    let response = get(
        &state,
        &authorize_uri(&[("redirect_uri", "https://evil.example/cb")]),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(response.headers().get("location").is_none());
    assert!(
        response.headers()[CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(
        body_text(response)
            .await
            .contains("This request cannot be approved")
    );
}

#[tokio::test]
async fn unknown_state_gets_the_expired_request_page() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = get(&state, "/oauth/callback?code=auth-code&state=nope").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        response.headers()[CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    let body = body_text(response).await;
    assert!(body.contains("This request expired"));
    assert!(body.contains("https://app.fideslayer.com"));
}

#[tokio::test]
async fn stored_unparseable_redirect_gets_the_error_page() {
    let state = oauth_test_state("https://mcp.example", None);
    state.oauth_pending.insert(
        "gw".into(),
        PendingAuthorization {
            client_redirect_uri: "not a url".into(),
            client_state: None,
        },
    );

    let response = get(&state, "/oauth/callback?code=auth-code&state=gw").await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        body_text(response)
            .await
            .contains("This request cannot be approved")
    );
}
