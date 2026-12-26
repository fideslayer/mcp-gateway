use std::{collections::BTreeMap, sync::Arc};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::{
    gateway_configuration::GatewayConfiguration,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog},
};

pub(crate) fn test_state() -> Arc<AppState> {
    Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config: GatewayConfiguration {
            bind: "127.0.0.1:8080".parse().unwrap(),
            require_auth: true,
            downstream_api_key: "test-key".into(),
            downstream_context_secret: "test-secret".into(),
            auth_service_url: "http://auth-service:8788".into(),
            auth_service_api_key: "test-key".into(),
            authorization_server: "https://issuer.example/".into(),
            authorization_server_internal_url: None,
            required_scope: "fideslayer:read".into(),
            write_scope: "fideslayer:write".into(),
            resource_uri: "http://127.0.0.1:8080/mcp".into(),
            resource_metadata_url: "http://127.0.0.1:8080/mcp/.well-known/oauth-protected-resource"
                .into(),
            allowed_origins: vec!["http://127.0.0.1:8080".into()],
            service_base_urls: BTreeMap::from([("registry".into(), "http://api:8787".into())]),
            posthog: None,
            oauth_client_id: None,
            approval_page_url: None,
            allow_insecure_authorization_server: false,
            oauth_authorize_url: None,
            oauth_token_url: None,
            oauth_revocation_url: None,
            oauth_send_audience: true,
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
async fn serves_protected_resource_metadata_at_the_rfc_9728_path_suffix_url() {
    let request = Request::get("/.well-known/oauth-protected-resource/mcp")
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
