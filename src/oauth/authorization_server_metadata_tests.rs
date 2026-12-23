use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{oauth_routes, oauth_test_state::oauth_test_state};

async fn metadata_response(resource_uri: &str) -> axum::response::Response {
    oauth_routes()
        .with_state(oauth_test_state(resource_uri, None))
        .oneshot(
            Request::get("/.well-known/oauth-authorization-server")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn advertises_gateway_endpoints_and_pkce_contract() {
    let response = metadata_response("https://mcp.example").await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({
            "issuer": "https://mcp.example",
            "authorization_endpoint": "https://mcp.example/oauth/authorize",
            "token_endpoint": "https://mcp.example/oauth/token",
            "registration_endpoint": "https://mcp.example/register",
            "response_types_supported": ["code"],
            "grant_types_supported": ["authorization_code", "refresh_token"],
            "code_challenge_methods_supported": ["S256"],
            "token_endpoint_auth_methods_supported": ["none"],
            "revocation_endpoint": "https://mcp.example/oauth/revoke",
            "revocation_endpoint_auth_methods_supported": ["none"],
            "client_id_metadata_document_supported": true,
        })
    );
}

#[tokio::test]
async fn issuer_ignores_a_trailing_slash_on_the_resource_uri() {
    let response = metadata_response("https://mcp.example/").await;

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let value = serde_json::from_slice::<serde_json::Value>(&body).unwrap();
    assert_eq!(value["issuer"], "https://mcp.example");
    assert_eq!(
        value["registration_endpoint"],
        "https://mcp.example/register"
    );
}

#[tokio::test]
async fn allows_browser_cors_reads() {
    let response = metadata_response("https://mcp.example").await;

    assert_eq!(response.headers()["access-control-allow-origin"], "*");
}
