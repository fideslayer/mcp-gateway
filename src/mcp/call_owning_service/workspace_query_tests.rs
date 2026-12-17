use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Router, routing::get};
use http::request::Request;
use serde_json::json;

use super::call_owning_service_test_support::{capture_query, config};
use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        AppState, McpGateway,
        available_mcp_tool_catalog::{
            AvailableMcpToolCatalog, available_mcp_tool_catalog_test_support::workspace_query_tool,
        },
    },
};

#[tokio::test]
async fn injects_selected_workspace_into_workspace_query_parameters() {
    assert_workspace_query_forwarded(json!({ "workspace_id": "workspace_456" })).await;
}

#[tokio::test]
async fn injects_query_group_workspace_into_workspace_query_parameters() {
    assert_workspace_query_forwarded(json!({ "query": { "workspace_id": "workspace_456" } })).await;
}

async fn assert_workspace_query_forwarded(arguments: serde_json::Value) {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/api/v1/systems", get(capture_query))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    let tool = workspace_query_tool(format!("http://{address}"));
    let gateway = McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config: config(),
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
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    });
    gateway
        .call_owning_service(&tool, arguments, &request.into_parts().0)
        .await
        .unwrap();
    assert_eq!(
        captured.lock().unwrap().take().unwrap()["x-query-workspace-id"],
        "workspace_456"
    );
}
