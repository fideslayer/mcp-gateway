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
            available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
        },
    },
};

#[tokio::test]
async fn forwards_only_signed_service_identity_never_caller_bearer() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/items", get(capture))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    let tool = read_only_available_mcp_tool(format!("http://{address}"));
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
    request.headers_mut().insert(
        "x-untrusted-client-header",
        "must-not-forward".parse().unwrap(),
    );
    request.headers_mut().insert(
        "x-fideslayer-context-name",
        "Client%20Choice".parse().unwrap(),
    );
    request
        .extensions_mut()
        .insert(crate::auth::VerifiedProfile {
            name: Some("Verified".into()),
            client_name: None,
        });
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: Some("workspace_456".into()),
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    });
    gateway
        .call_owning_service(
            &tool,
            json!({ "workspace_id": "workspace_456", "name": "Tool Choice" }),
            &request.into_parts().0,
        )
        .await
        .unwrap();
    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["x-fideslayer-context-version"], "v2");
    assert_eq!(headers["x-fideslayer-context-sub"], "user_123");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert!(headers.contains_key("x-fideslayer-context-signature"));
    assert_eq!(headers["x-fideslayer-context-name"], "Verified");
    assert!(!headers.contains_key("authorization"));
    assert!(!headers.contains_key("x-untrusted-client-header"));
}
