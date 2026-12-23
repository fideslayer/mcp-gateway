use axum::http::StatusCode;

use super::register_client_test_support::register;

#[tokio::test]
async fn returns_the_shared_public_client_without_a_secret() {
    let (status, body) = register(
        Some("shared-public-client"),
        r#"{"redirect_uris":["http://localhost:51234/callback"]}"#,
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        body,
        serde_json::json!({
            "client_id": "shared-public-client",
            "redirect_uris": ["http://localhost:51234/callback"],
            "token_endpoint_auth_method": "none",
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
        })
    );
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let (status, body) = register(
        None,
        r#"{"redirect_uris":["http://localhost:51234/callback"]}"#,
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"], "oauth_not_configured");
}

#[tokio::test]
async fn an_oversize_registration_gets_an_oauth_error() {
    let body = " ".repeat(3 * 1024 * 1024);

    let (status, body) = register(Some("shared-public-client"), &body).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body["error"], "invalid_request");
    assert!(body["error_description"].is_string());
    assert!(body["trace_id"].is_string());
}
