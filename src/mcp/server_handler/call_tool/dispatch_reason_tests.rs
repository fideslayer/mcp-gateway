use std::{future::IntoFuture, sync::Arc};

use axum::{
    Extension, Json, Router,
    body::{Body, to_bytes},
    http::{Request, header::ACCEPT},
    routing::post,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::json;
use tower::ServiceExt;

use crate::{
    auth::{AuthenticatedMcpPrincipal, log_buffer_test_support::LogBuffer},
    main_tests::test_state,
    mcp::{McpGateway, streamable_http_config},
};

#[tokio::test]
async fn a_non_writer_call_logs_the_missing_write_capability() {
    let (reply, logs) = call_create_system(&["read"], "http://127.0.0.1:1".into()).await;
    assert!(reply.contains("\"error\""), "{reply}");
    assert!(logs.contains("write_capability_missing"), "{logs}");
}

#[tokio::test]
async fn a_refused_write_call_logs_the_denial() {
    let app = Router::new().route(
        "/v1/authorize",
        post(|| async { Json(json!({ "allow": false })) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());
    let (reply, logs) = call_create_system(&["read", "write"], url).await;
    assert!(reply.contains("\"isError\":true"), "{reply}");
    assert!(logs.contains("mutation_authorization_denied"), "{logs}");
}

async fn call_create_system(capabilities: &[&str], auth_service_url: String) -> (String, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let mut state = Arc::into_inner(test_state()).unwrap();
    state.config.auth_service_url = auth_service_url;
    let state = Arc::new(state);
    let service = StreamableHttpService::new(
        move || Ok(McpGateway::new(state.clone())),
        NeverSessionManager::default().into(),
        streamable_http_config(vec!["localhost".into()], vec![]),
    );
    let app =
        Router::new()
            .nest_service("/mcp", service)
            .layer(Extension(AuthenticatedMcpPrincipal {
                subject: "user_123".into(),
                workspace_id: Some("workspace_456".into()),
                workspace_ids: vec!["workspace_456".into()],
                scopes: capabilities
                    .iter()
                    .map(|capability| format!("fideslayer:{capability}"))
                    .collect(),
                effective_capabilities: capabilities.iter().map(|&c| c.into()).collect(),
            }));
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
        "name": "registry__create_system",
        "arguments": { "workspace_id": "workspace_456", "body": {} },
    } });
    let request = Request::post("/mcp")
        .header("host", "localhost")
        .header("authorization", "Bearer caller-token")
        .header(ACCEPT, "application/json, text/event-stream")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (String::from_utf8(bytes.to_vec()).unwrap(), logs.contents())
}
