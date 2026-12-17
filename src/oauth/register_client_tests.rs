use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{oauth_routes, oauth_test_state::oauth_test_state};

async fn register(client_id: Option<&str>, body: &str) -> (StatusCode, serde_json::Value) {
    let response = oauth_routes()
        .with_state(oauth_test_state("https://mcp.example", client_id))
        .oneshot(
            Request::post("/register")
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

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
async fn answers_503_when_the_shared_client_is_not_configured() {
    let (status, body) = register(
        None,
        r#"{"redirect_uris":["http://localhost:51234/callback"]}"#,
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, serde_json::json!({"error": "oauth_not_configured"}));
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
