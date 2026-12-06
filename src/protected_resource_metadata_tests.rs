use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use tower::ServiceExt;

use crate::main_tests::test_state;

#[tokio::test]
async fn mcp_relative_protected_resource_metadata_advertises_the_configured_contract() {
    let mut state = (*test_state()).clone();
    state.config.oauth_client_id = Some("gateway-client".into());
    let response = super::gateway_routes()
        .with_state(Arc::new(state))
        .oneshot(
            Request::get("/mcp/.well-known/oauth-protected-resource")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({
            "resource": "http://127.0.0.1:8080/mcp",
            "authorization_servers": ["http://127.0.0.1:8080/mcp"],
            "scopes_supported": ["fideslayer:read", "fideslayer:write"],
        })
    );
}

#[tokio::test]
async fn protected_resource_metadata_names_auth0_when_oauth_client_id_is_unset() {
    let response = super::gateway_routes()
        .with_state(test_state())
        .oneshot(
            Request::get("/mcp/.well-known/oauth-protected-resource")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({
            "resource": "http://127.0.0.1:8080/mcp",
            "authorization_servers": ["https://issuer.example/"],
            "scopes_supported": ["fideslayer:read", "fideslayer:write"],
        })
    );
}
