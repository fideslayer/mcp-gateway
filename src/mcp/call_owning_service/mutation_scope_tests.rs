use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Json, Router, routing::post};
use http::request::Request;
use serde_json::json;

use super::{
    super::{
        AppState, McpGateway,
        available_mcp_tool_catalog::{
            AvailableMcpToolCatalog,
            available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
        },
    },
    call_owning_service_test_support::{capture, config},
};
use crate::auth::AuthenticatedMcpPrincipal;

#[tokio::test]
async fn allows_mutations_with_the_separate_write_scope() {
    assert_mutation_forwarded(
        vec!["fideslayer:read", "fideslayer:write"],
        vec!["read", "write"],
    )
    .await;
}

#[tokio::test]
async fn denies_mutations_without_an_effective_write_capability() {
    assert_mutation_blocked(vec!["fideslayer:read", "fideslayer:write"], vec!["read"]).await;
}

#[tokio::test]
async fn denies_mutations_without_the_separate_write_scope() {
    assert_mutation_blocked(vec!["fideslayer:read"], vec!["read", "write"]).await;
}

async fn allow_mutation() -> Json<serde_json::Value> {
    Json(json!({ "allow": true }))
}

async fn assert_mutation_forwarded(scopes: Vec<&str>, effective_capabilities: Vec<&str>) {
    let captured = capture_mutation(scopes, effective_capabilities).await;
    let headers = captured.lock().unwrap().take().unwrap();
    assert!(!headers.contains_key("authorization"));
}

async fn assert_mutation_blocked(scopes: Vec<&str>, effective_capabilities: Vec<&str>) {
    let captured = capture_mutation(scopes, effective_capabilities).await;
    assert!(captured.lock().unwrap().is_none());
}

async fn capture_mutation(
    scopes: Vec<&str>,
    effective_capabilities: Vec<&str>,
) -> Arc<Mutex<Option<http::HeaderMap>>> {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/v1/authorize", post(allow_mutation))
        .route("/items", post(capture))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let service_url = format!("http://{}", listener.local_addr().unwrap());
    let tool = mutating_available_mcp_tool(service_url.clone());
    tokio::spawn(axum::serve(listener, app).into_future());
    let mut config = config();
    config.auth_service_url = service_url;
    let gateway = McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config,
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::default(),
    }));
    let mut request = Request::new(());
    request
        .headers_mut()
        .insert("authorization", "Bearer caller-token".parse().unwrap());
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: Some("workspace_456".into()),
        workspace_ids: vec!["workspace_456".into()],
        scopes: scopes.into_iter().map(Into::into).collect(),
        effective_capabilities: effective_capabilities.into_iter().map(Into::into).collect(),
    });
    gateway
        .call_owning_service(
            &tool,
            json!({ "workspace_id": "workspace_456", "body": {} }),
            &request.into_parts().0,
        )
        .await
        .or_else(super::tool_error::ToolError::into_tool_reply)
        .unwrap();
    captured
}
