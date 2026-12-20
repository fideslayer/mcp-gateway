use std::sync::Arc;

use axum::http::StatusCode;

use super::{
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{
        assert_temporarily_unavailable, fake_auth0, fake_auth0_reply, forwarded, revoke_request,
    },
};

#[tokio::test]
async fn forwards_only_the_token_hint_and_the_configured_client() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(
        &state,
        revoke_request(
            "token=rt&token_type_hint=refresh_token&client_id=sent-by-client&client_secret=leak&audience=other-api",
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let fields = forwarded(&seen);
    assert_eq!(fields.len(), 3);
    assert_eq!(fields["token"], "rt");
    assert_eq!(fields["token_type_hint"], "refresh_token");
    assert_eq!(fields["client_id"], "shared-public-client");
}

#[tokio::test]
async fn drops_a_token_type_hint_other_than_refresh_or_access_token() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    send(&state, revoke_request("token=rt&token_type_hint=id_token")).await;

    assert!(!forwarded(&seen).contains_key("token_type_hint"));
}

#[tokio::test]
async fn upstream_401_is_passed_through() {
    let (auth0, _seen) = fake_auth0(StatusCode::UNAUTHORIZED).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn upstream_5xx_is_answered_as_502() {
    let (auth0, _seen) = fake_auth0(StatusCode::SERVICE_UNAVAILABLE).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=rt")).await;

    assert_temporarily_unavailable(response).await;
}

#[tokio::test]
async fn unreachable_upstream_is_answered_as_502() {
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = "http://127.0.0.1:1/".into();

    let response = send(&state, revoke_request("token=rt")).await;

    assert_temporarily_unavailable(response).await;
}

#[tokio::test]
async fn a_successful_answer_keeps_the_upstream_content_type() {
    let (auth0, _seen) = fake_auth0_reply(StatusCode::OK, "text/plain; charset=utf-8", "").await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[axum::http::header::CONTENT_TYPE],
        "text/plain; charset=utf-8"
    );
}
