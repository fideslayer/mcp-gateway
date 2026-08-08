use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Router, extract::State, http::HeaderMap, routing::post};
use http::request::Request;
use serde_json::json;

use crate::{
    auth::Principal,
    config::Config,
    mcp::{AppState, McpGateway, ToolCatalog},
};

async fn capture_headers(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({"result": {}}))
}

#[tokio::test]
async fn proxy_forwards_only_signed_downstream_context() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/mcp", post(capture_headers))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    let catalog = catalog();
    let tool = catalog.get("list_flows", false).unwrap().clone();
    let gateway = McpGateway::new(Arc::new(AppState {
        config: config(format!("http://{address}")),
        client: reqwest::Client::new(),
        catalog,
    }));
    let mut request = Request::new(());
    request.extensions_mut().insert(Principal {
        subject: "user_123".into(),
        workspace_id: "workspace_456".into(),
        scopes: vec!["fideslayer:read".into()],
    });

    gateway
        .proxy(&tool, json!({}), &request.into_parts().0)
        .await
        .unwrap();

    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["x-fideslayer-context-version"], "v1");
    assert_eq!(headers["x-fideslayer-context-sub"], "user_123");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert!(headers.contains_key("x-fideslayer-context-issued-at"));
    assert!(headers.contains_key("x-fideslayer-context-nonce"));
    assert!(headers.contains_key("x-fideslayer-context-signature"));
    assert!(!headers.contains_key("authorization"));
    assert!(!headers.contains_key("x-fideslayer-principal-sub"));
    assert!(!headers.contains_key("x-fideslayer-workspace-id"));
}

fn catalog() -> ToolCatalog {
    ToolCatalog::from_openapi(json!({
        "paths": { "/flows": { "get": { "x-fideslayer-mcp": {
            "name": "list_flows", "readOnly": true
        }}}}
    }))
    .unwrap()
}

fn config(product_api_url: String) -> Config {
    Config {
        bind: "127.0.0.1:8080".parse().unwrap(),
        product_api_url,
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
    }
}
