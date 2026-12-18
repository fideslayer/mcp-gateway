use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, Response, header::ACCEPT},
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{
    gateway_routes::gateway_routes,
    main_tests::test_state,
    mcp::{McpGateway, streamable_http_config},
};

/// Mirrors the production composition in `main`: routes, then the /mcp service.
fn mcp_app() -> Router {
    let state = test_state();
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        NeverSessionManager::default().into(),
        streamable_http_config(vec!["localhost".into()], vec![]),
    );
    gateway_routes()
        .nest_service("/mcp", mcp_service)
        .with_state(state)
}

pub(super) async fn send(body: &Value, protocol_header: Option<&str>) -> Response<Body> {
    let mut builder = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, "application/json, text/event-stream")
        .header("content-type", "application/json");
    if let Some(version) = protocol_header {
        builder = builder.header("mcp-protocol-version", version);
    }
    mcp_app()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap()
}

/// Returns the JSON-RPC message from either an `application/json` or an SSE response.
pub(super) async fn rpc_message(response: Response<Body>) -> Value {
    let is_sse = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/event-stream"));
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    if is_sse {
        let data = text
            .lines()
            .find_map(|line| line.strip_prefix("data:"))
            .expect("SSE response carries a data line");
        serde_json::from_str(data.trim()).expect("SSE data is JSON")
    } else {
        serde_json::from_str(&text).expect("response body is JSON")
    }
}

pub(super) fn initialize_request(protocol_version: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": protocol_version,
            "capabilities": {},
            "clientInfo": { "name": "initialize-test", "version": "0.0.0" },
        },
    })
}
