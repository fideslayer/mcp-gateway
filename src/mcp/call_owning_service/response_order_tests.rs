use std::{future::IntoFuture, sync::Arc};

use axum::{Router, routing::get};
use http::Request;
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

// Raw mock HTTP bytes: using Json<Value> here would hide the upstream ordering.
const EXPORT: &str = concat!(
    r#"{"version":"2.0.0","systems":[{"name":"System","environments":{"alpha":{"prompt":"a"},"environments":{"prompt":"e"},"name":{"prompt":"n"},"zulu":{"prompt":"z"}},"flows":["#,
    r#"{"name":"Flow","instructions":" keep\n ","mermaid_flowchart":"flowchart LR\n A-->B"},{"name":"Empty","instructions":""}]}]}"#,
);
// Non-export objects must retain owner order, not acquire Registry field policy.
const OTHER: &str =
    r#"{"z":0,"name":"last","environments":{"z":1,"a":2},"array":[{"z":1,"a":2},3,1]}"#;

#[tokio::test]
async fn preserves_owner_json_order_through_http_to_mcp_text() {
    assert_response(EXPORT.to_owned(), EXPORT).await;
    assert_response(OTHER.to_owned(), OTHER).await;
    // Pretty upstream bytes are emitted compact, with key order unchanged.
    let value: serde_json::Value = serde_json::from_str(EXPORT).unwrap();
    let keys: Vec<_> = value.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["version", "systems"]);
    assert_response(serde_json::to_string_pretty(&value).unwrap(), EXPORT).await;
}

async fn assert_response(body: String, expected: &str) {
    let app = Router::new().route(
        "/api/v1/workspaces/{workspace_id}/export",
        get(move || {
            let body = body.clone();
            async move { ([("content-type", "application/json")], body) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tool = workspace_path_tool(format!("http://{}", listener.local_addr().unwrap()));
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
    for _ in 0..3 {
        let result = gateway
            .call_owning_service(
                &tool,
                json!({ "path": { "workspace_id": "workspace_456" } }),
                &parts,
            )
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(false));
        let serialized = serde_json::to_value(result).unwrap();
        assert_eq!(serialized["content"].as_array().unwrap().len(), 1);
        assert_eq!(serialized["content"][0]["type"], "text");
        assert_eq!(serialized["content"][0]["text"].as_str().unwrap(), expected);
    }
    server.abort();
}
