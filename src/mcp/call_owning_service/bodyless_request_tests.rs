use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Json, Router, extract::State, routing::any};
use http::{HeaderMap, Method, header::CONTENT_LENGTH, request::Request};
use serde_json::{Value, json};

use super::call_owning_service_test_support::config;
use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        AppState, McpGateway,
        available_mcp_tool_catalog::{
            AvailableMcpToolCatalog,
            available_mcp_tool_catalog_test_support::bodyless_available_mcp_tool,
        },
    },
};

type Captured = Arc<Mutex<Option<(String, Option<String>)>>>;

#[tokio::test]
async fn sends_content_length_zero_only_for_bodyless_post_put_and_patch() {
    for (method, expected) in [
        (Method::GET, None),
        (Method::DELETE, None),
        (Method::POST, Some("0")),
        (Method::PUT, Some("0")),
        (Method::PATCH, Some("0")),
    ] {
        let (received_method, content_length) = send_bodyless(method.clone()).await;
        assert_eq!(received_method, method.as_str());
        assert_eq!(content_length.as_deref(), expected, "{method}");
    }
}

async fn send_bodyless(method: Method) -> (String, Option<String>) {
    let captured: Captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/items", any(capture_method))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());
    let tool = bodyless_available_mcp_tool(method, base_url);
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
    captured.lock().unwrap().take().unwrap()
}

async fn capture_method(
    State(captured): State<Captured>,
    method: Method,
    headers: HeaderMap,
) -> Json<Value> {
    let content_length = headers
        .get(CONTENT_LENGTH)
        .map(|value| value.to_str().unwrap().to_owned());
    *captured.lock().unwrap() = Some((method.to_string(), content_length));
    Json(json!({"result": {}}))
}
