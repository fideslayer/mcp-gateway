use std::{future::IntoFuture, sync::Arc};

use axum::{Router, routing::get};
use http::{Request, StatusCode};
use rmcp::{ErrorData as McpError, model::CallToolResult};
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

#[tokio::test]
async fn unreadable_success_reply_is_an_error_with_trace_code() {
    let error = call_with("test__export", true, StatusCode::OK, "<html>")
        .await
        .expect_err("an unreadable 2xx reply must fail");
    assert!(
        error.message.contains("the reply is not valid JSON"),
        "{}",
        error.message
    );
    assert!(error.message.contains("Trace code:"), "{}", error.message);
}

#[tokio::test]
async fn empty_success_reply_stays_successful() {
    let result = call_with("test__export", true, StatusCode::OK, "")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn unreadable_error_reply_stays_a_tool_error() {
    let result = call_with("test__export", true, StatusCode::BAD_GATEWAY, "<html>")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(true));
}

#[tokio::test]
async fn raw_artifact_replies_stay_null_successes() {
    for name in ["registry__artifact", "registry__signed_artifact"] {
        let result = call_with(name, true, StatusCode::OK, "%PDF-1.7 raw bytes")
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(false), "{name}");
    }
}

/// Serves one reply from a local server and calls the owning-service path.
pub(super) async fn call_with(
    tool_name: &str,
    read_only: bool,
    status: StatusCode,
    body: &'static str,
) -> Result<CallToolResult, McpError> {
    let app = Router::new().route(
        "/api/v1/workspaces/{workspace_id}/export",
        get(move || async move { (status, [("content-type", "application/json")], body) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut tool = workspace_path_tool(format!("http://{}", listener.local_addr().unwrap()));
    tool.name = tool_name.into();
    tool.read_only = read_only;
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let gateway = McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config: config(),
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::default(),
    }));
    let mut request = Request::new(());
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: None,
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    });
    let parts = request.into_parts().0;
    let result = gateway
        .call_owning_service(
            &tool,
            json!({ "path": { "workspace_id": "workspace_456" } }),
            &parts,
        )
        .await;
    server.abort();
    result
}
