use std::{
    future::IntoFuture,
    io::{Read, Write},
    sync::Arc,
};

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

pub(super) const JSON_200: &[u16] = &[200];
pub(super) const NO_JSON: &[u16] = &[];

/// Serves one reply from a local server and calls the owning-service path.
pub(super) async fn call_with(
    tool_name: &str,
    read_only: bool,
    json_statuses: &'static [u16],
    status: StatusCode,
    body: &'static str,
) -> Result<CallToolResult, McpError> {
    let app = Router::new().route(
        "/api/v1/workspaces/{workspace_id}/export",
        get(move || async move { (status, [("content-type", "application/json")], body) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let result = call_at(tool_name, read_only, json_statuses, base_url).await;
    server.abort();
    result
}

/// Sends a 200 whose Content-Length is larger than its body, then closes.
pub(super) async fn call_with_cut_off_reply(
    tool_name: &str,
    read_only: bool,
    json_statuses: &'static [u16],
) -> Result<CallToolResult, McpError> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut request = [0; 4096];
        let _ = socket.read(&mut request);
        socket
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n{\"partial\":")
            .unwrap();
    });
    call_at(tool_name, read_only, json_statuses, base_url).await
}

async fn call_at(
    tool_name: &str,
    read_only: bool,
    json_statuses: &'static [u16],
    base_url: String,
) -> Result<CallToolResult, McpError> {
    let mut tool = workspace_path_tool(base_url);
    tool.name = tool_name.into();
    tool.read_only = read_only;
    tool.json_statuses = json_statuses.to_vec();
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
    gateway
        .call_owning_service(
            &tool,
            json!({ "path": { "workspace_id": "workspace_456" } }),
            &parts,
        )
        .await
        .or_else(|error| error.into_tool_reply())
}
