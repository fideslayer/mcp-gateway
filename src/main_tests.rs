use std::{collections::BTreeMap, sync::Arc};

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::{
    gateway_configuration::GatewayConfiguration,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog},
};

fn test_state() -> Arc<AppState> {
    Arc::new(AppState {
        oauth_pending: Default::default(),
        config: GatewayConfiguration {
            bind: "127.0.0.1:8080".parse().unwrap(),
            require_auth: true,
            downstream_api_key: "test-key".into(),
            downstream_context_secret: "test-secret".into(),
            auth_service_url: "http://auth-service:8788".into(),
            auth_service_api_key: "test-key".into(),
            authorization_server: "https://issuer.example/".into(),
            required_scope: "fideslayer:read".into(),
            write_scope: "fideslayer:write".into(),
            resource_uri: "http://127.0.0.1:8080/mcp".into(),
            resource_metadata_url: "http://127.0.0.1:8080/mcp/.well-known/oauth-protected-resource"
                .into(),
            allowed_origins: vec!["http://127.0.0.1:8080".into()],
            service_base_urls: BTreeMap::from([("registry".into(), "http://api:8787".into())]),
            posthog: None,
            oauth_client_id: None,
        },
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
            "registry".into(),
            "http://api:8787".into(),
        )]))
        .unwrap(),
    })
}

#[tokio::test]
async fn serves_protected_resource_metadata_at_the_mcp_relative_url() {
    let request = Request::get("/mcp/.well-known/oauth-protected-resource")
        .body(Body::empty())
        .unwrap();

    let response = super::gateway_routes()
        .with_state(test_state())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn serves_protected_resource_metadata_at_the_canonical_url() {
    let request = Request::get("/.well-known/oauth-protected-resource")
        .body(Body::empty())
        .unwrap();

    let response = super::gateway_routes()
        .with_state(test_state())
        .oneshot(request)
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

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
