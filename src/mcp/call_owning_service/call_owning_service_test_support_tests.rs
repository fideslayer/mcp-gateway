use std::sync::{Arc, Mutex};

use axum::{
    extract::{Query, State},
    http::HeaderMap,
};
use serde_json::json;

use crate::gateway_configuration::GatewayConfiguration;

pub(super) async fn capture(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({"result": {}}))
}

pub(super) async fn capture_query(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> axum::Json<serde_json::Value> {
    let mut headers = HeaderMap::new();
    for (name, value) in &query {
        let header_name = format!("x-query-{}", name.replace('_', "-"));
        headers.insert(
            header_name.parse::<http::header::HeaderName>().unwrap(),
            value.parse().unwrap(),
        );
    }
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({"result": {}}))
}

pub(super) fn config() -> GatewayConfiguration {
    GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        authorization_server_internal_url: None,
        required_scope: "fideslayer:read".into(),
        write_scope: "fideslayer:write".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        allowed_origins: vec!["https://mcp.example".into()],
        service_base_urls: std::collections::BTreeMap::new(),
        posthog: None,
        oauth_client_id: None,
        approval_page_url: None,
        allow_insecure_authorization_server: false,
        oauth_authorize_url: None,
        oauth_token_url: None,
        oauth_revocation_url: None,
        oauth_send_audience: true,
    }
}
