use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::{MethodRouter, post},
};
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
async fn an_auth_service_refusal_gives_the_denied_reason() {
    let reason = refused_reason(post(refuse)).await;
    assert_eq!(reason, "mutation_authorization_denied");
}

#[tokio::test]
async fn an_auth_service_failure_gives_the_unavailable_reason() {
    let reason = refused_reason(post(fail)).await;
    assert_eq!(reason, "mutation_authorization_unavailable");
}

async fn refuse() -> Json<serde_json::Value> {
    Json(json!({ "allow": false }))
}

async fn fail() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

async fn refused_reason(authorize: MethodRouter<Arc<Mutex<Option<HeaderMap>>>>) -> &'static str {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/v1/authorize", authorize)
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
        scopes: vec!["fideslayer:read".into(), "fideslayer:write".into()],
        effective_capabilities: vec!["read".into(), "write".into()],
    });
    let Err(error) = gateway
        .call_owning_service(
            &tool,
            json!({ "workspace_id": "workspace_456", "body": {} }),
            &request.into_parts().0,
        )
        .await
    else {
        panic!("expected the mutation to be refused");
    };
    assert!(captured.lock().unwrap().is_none());
    error.reason()
}
