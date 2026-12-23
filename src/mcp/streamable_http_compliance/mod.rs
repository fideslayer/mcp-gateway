use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode, header::ACCEPT},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{auth::AuthenticatedMcpPrincipal, main_tests::test_state, mcp::mcp_routes};

pub(super) const ACCEPT_BOTH: &str = "application/json, text/event-stream";

pub(super) fn mcp_app() -> Router {
    mcp_routes::<()>(test_state(), vec!["localhost".to_owned()], vec![])
}

pub(super) fn principal() -> AuthenticatedMcpPrincipal {
    AuthenticatedMcpPrincipal {
        subject: "compliance-test-user".into(),
        workspace_id: None,
        workspace_ids: vec![],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    }
}

pub(super) async fn send(request: Request<Body>) -> Response<Body> {
    mcp_app().oneshot(request).await.unwrap()
}

pub(super) fn post_request(body: &str, headers: &[(&str, &str)]) -> Request<Body> {
    let mut builder = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, ACCEPT_BOTH)
        .header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let mut request = builder.body(Body::from(body.to_owned())).unwrap();
    // Mirrors authenticate_mcp_request, which attaches the principal before the MCP service runs.
    request.extensions_mut().insert(principal());
    request
}

pub(super) async fn post_json(body: Value) -> Response<Body> {
    send(post_request(&body.to_string(), &[])).await
}

pub(super) async fn body_text(response: Response<Body>) -> String {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Returns the JSON-RPC message from either an `application/json` or an SSE response.
pub(super) async fn rpc_message(response: Response<Body>) -> Value {
    let is_sse = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/event-stream"));
    let text = body_text(response).await;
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

pub(super) fn initialize_request(id: u64, protocol_version: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": protocol_version,
            "capabilities": {},
            "clientInfo": { "name": "compliance-test", "version": "0.0.0" },
        },
    })
}

mod initialize_tests;
mod protocol_version_tests;
mod router_tests;
mod trace_code_tests;
mod transport_tests;
