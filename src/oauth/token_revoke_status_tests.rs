use std::sync::Arc;

use axum::{body::to_bytes, http::StatusCode};

use super::{
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{fake_auth0_with_body, revoke_request},
};

/// Auth0 answers that mean the token is unknown, expired or already revoked (RFC 7009 2.2).
const TOKEN_ERRORS: [&str; 2] = [
    r#"{"error":"invalid_grant"}"#,
    r#"{"error":"invalid_token"}"#,
];

/// Auth0 answers that name the client, the request or an unsupported hint. They pass through.
const OTHER_ERRORS: [&str; 5] = [
    r#"{"error":"invalid_client"}"#,
    r#"{"error":"invalid_request"}"#,
    r#"{"error":"unauthorized_client"}"#,
    r#"{"error":"unsupported_token_type"}"#,
    r#"{"error":"upstream"}"#,
];

#[tokio::test]
async fn a_token_400_from_upstream_is_answered_as_200() {
    for body in TOKEN_ERRORS {
        let (auth0, _seen) = fake_auth0_with_body(StatusCode::BAD_REQUEST, body).await;
        let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
        Arc::make_mut(&mut state).config.authorization_server = auth0;

        let response = send(&state, revoke_request("token=already-revoked")).await;

        assert_eq!(response.status(), StatusCode::OK, "{body}");
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert!(bytes.is_empty(), "{body}");
    }
}

#[tokio::test]
async fn any_other_400_from_upstream_passes_through_with_its_body() {
    for body in OTHER_ERRORS {
        let (auth0, _seen) = fake_auth0_with_body(StatusCode::BAD_REQUEST, body).await;
        let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
        Arc::make_mut(&mut state).config.authorization_server = auth0;

        let response = send(&state, revoke_request("token=rt")).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(bytes.as_ref(), body.as_bytes(), "{body}");
    }
}
