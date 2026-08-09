use std::sync::{Arc, Mutex};

use axum::{extract::State, http::HeaderMap};
use serde_json::json;

use crate::config::Config;

pub(super) async fn capture(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({"result": {}}))
}

pub(super) fn config() -> Config {
    Config {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        allow_mutations: false,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        jwt_issuer: "https://issuer.example/".into(),
        jwt_audience: "https://mcp.example".into(),
        jwks_url: "https://issuer.example/.well-known/jwks.json".into(),
        workspace_claim: "workspace_id".into(),
        required_scope: "fideslayer:read".into(),
        resource_uri: "https://mcp.example".into(),
        service_base_urls: std::collections::BTreeMap::new(),
    }
}
