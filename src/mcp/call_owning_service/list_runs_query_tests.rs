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
            AvailableMcpToolCatalog, list_runs_query_fixture::list_runs_query_tool,
        },
    },
};

/// Forwards the new `system_id`/`flow_id` filters to Registry's query string while
/// still validating and consuming the caller's workspace selection, so adding these
/// filters neither bypasses workspace authorization nor leaks it into the query.
#[tokio::test]
async fn forwards_system_and_flow_filters_without_leaking_workspace_into_the_query() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/api/v1/runs", get(capture_query))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    let tool = list_runs_query_tool(format!("http://{address}"));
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
    let arguments = json!({
        "workspace_id": "workspace_456",
        "query": { "system_id": "system_1", "flow_id": "flow_1" }
    });

    gateway
        .call_owning_service(&tool, arguments, &request.into_parts().0)
        .await
        .unwrap();

    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["x-query-system-id"], "system_1");
    assert_eq!(headers["x-query-flow-id"], "flow_1");
    assert!(!headers.contains_key("x-query-workspace-id"));
}
