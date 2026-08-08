use std::sync::{Arc, Mutex};

use axum::{extract::State, http::HeaderMap};
use serde_json::json;

use crate::config::{Config, OpenApiService};

pub(super) async fn capture(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({"result": {}}))
}

pub(super) fn service(base_url: String) -> OpenApiService {
    OpenApiService {
        id: "test".into(),
        spec_url: None,
        spec_path: Some(write_spec()),
        base_url,
    }
}

fn write_spec() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("gateway-{}.json", rand::random::<u64>()));
    std::fs::write(
        &path,
        json!({ "paths": { "/items": { "get": { "x-mcp": { "name": "list" } } } } }).to_string(),
    )
    .unwrap();
    path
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
        openapi_services: vec![],
    }
}
