use axum::http::StatusCode;

use super::register_client_test_support::register;

#[tokio::test]
async fn rejects_a_redirect_outside_loopback() {
    let (status, body) = register(
        Some("shared-public-client"),
        r#"{"redirect_uris":["https://evil.example/callback"]}"#,
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, serde_json::json!({"error": "invalid_redirect_uri"}));
}

#[tokio::test]
async fn rejects_claude_look_alike_redirects() {
    for uri in [
        "https://claude.ai.evil.example/api/mcp/auth_callback",
        "https://claude.ai/api/mcp/auth_callback?x=1",
        "http://claude.ai/api/mcp/auth_callback",
    ] {
        let body = format!(r#"{{"redirect_uris":["{uri}"]}}"#);
        let (status, response) = register(Some("shared-public-client"), &body).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(
            response,
            serde_json::json!({"error": "invalid_redirect_uri"})
        );
    }
}

#[tokio::test]
async fn rejects_an_empty_redirect_list() {
    let (status, body) = register(Some("shared-public-client"), r#"{"redirect_uris":[]}"#).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, serde_json::json!({"error": "invalid_redirect_uri"}));
}

#[tokio::test]
async fn accepts_the_claude_connector_callbacks() {
    for uri in [
        "https://claude.ai/api/mcp/auth_callback",
        "https://claude.com/api/mcp/auth_callback",
    ] {
        let body = format!(r#"{{"redirect_uris":["{uri}"]}}"#);
        let (status, _) = register(Some("shared-public-client"), &body).await;

        assert_eq!(status, StatusCode::CREATED, "{uri} should register");
    }
}
