use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Router, routing::get};
use http::request::Request;
use serde_json::json;

use super::call_owning_service_test_support::{capture, config};
use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        AppState, McpGateway,
        available_mcp_tool_catalog::{
            AvailableMcpToolCatalog,
            caller_bearer::unscoped_read_only_fixture::unscoped_read_only_available_mcp_tool,
        },
    },
};

#[tokio::test]
async fn forwards_workspace_discovery_without_a_workspace_selection_or_signed_context() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/workspaces", get(capture))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tool =
        unscoped_read_only_available_mcp_tool(format!("http://{}", listener.local_addr().unwrap()));
    tokio::spawn(axum::serve(listener, app).into_future());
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
        workspace_id: None,
        workspace_ids: vec![],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    });

    gateway
        .call_owning_service(&tool, json!({}), &request.into_parts().0)
        .await
        .unwrap();

    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["authorization"], "Bearer caller-token");
    assert!(!headers.contains_key("x-fideslayer-context-workspace-id"));
    assert!(!headers.contains_key("x-fideslayer-context-signature"));
}
