use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    extract::{Path, State},
    routing::get,
};
use http::{HeaderMap, request::Request};
use serde_json::json;

use super::call_owning_service_test_support::config;
use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        AppState, McpGateway,
        available_mcp_tool_catalog::{
            AvailableMcpToolCatalog, available_mcp_tool_catalog_test_support::workspace_path_tool,
        },
    },
};

async fn capture_path(
    State(captured): State<Arc<Mutex<Option<HeaderMap>>>>,
    Path(workspace_id): Path<String>,
    mut headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    headers.insert("x-path-workspace-id", workspace_id.parse().unwrap());
    *captured.lock().unwrap() = Some(headers);
    axum::Json(json!({ "version": 2, "systems": [] }))
}

fn gateway() -> McpGateway {
    McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        config: config(),
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::default(),
    }))
}
fn parts() -> http::request::Parts {
    let mut request = Request::new(());
    request
        .headers_mut()
        .insert("authorization", "Bearer caller-token".parse().unwrap());
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: None,
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    });
    request.into_parts().0
}
#[tokio::test]
async fn selects_and_signs_the_workspace_named_in_the_path_group() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route(
            "/api/v1/workspaces/{workspace_id}/export",
            get(capture_path),
        )
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tool = workspace_path_tool(format!("http://{}", listener.local_addr().unwrap()));
    tokio::spawn(axum::serve(listener, app).into_future());

    gateway()
        .call_owning_service(
            &tool,
            json!({ "path": { "workspace_id": "workspace_456" } }),
            &parts(),
        )
        .await
        .unwrap();

    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["x-path-workspace-id"], "workspace_456");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert!(!headers.contains_key("authorization"));
}

#[tokio::test]
async fn rejects_a_path_workspace_that_disagrees_with_the_selected_workspace() {
    let error = gateway()
        .call_owning_service(
            &workspace_path_tool("http://127.0.0.1:9".into()),
            json!({ "workspace_id": "workspace_456", "path": { "workspace_id": "other" } }),
            &parts(),
        )
        .await
        .unwrap_err();

    assert_eq!(error.message, "workspace selection conflict");
}
