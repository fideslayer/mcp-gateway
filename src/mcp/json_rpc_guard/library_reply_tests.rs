//! The MCP library's own error replies, through the real routes.

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{error_reply::explain_refusals, main_tests::test_state, mcp::mcp_routes};

async fn send(body: Value, extra: &[(&str, &str)]) -> (StatusCode, String) {
    let app = mcp_routes(test_state(), vec!["localhost".into()], vec![]);
    let mut request = Request::post("/mcp")
        .header(header::HOST, "localhost")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(header::CONTENT_TYPE, "application/json");
    for (name, value) in extra {
        request = request.header(*name, *value);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = explain_refusals(app).oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 65536).await.unwrap();
    (status, String::from_utf8(body.into()).unwrap())
}

/// The JSON-RPC message of a JSON reply or of a one-event stream.
fn message(body: &str) -> Value {
    let mut data = body.lines().filter_map(|line| line.strip_prefix("data: "));
    let data = data.rfind(|line| !line.is_empty());
    serde_json::from_str(data.unwrap_or(body)).unwrap()
}

#[tokio::test]
async fn an_unsupported_protocol_version_keeps_its_cause_but_not_the_value() {
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });

    let (status, body) = send(ping, &[("mcp-protocol-version", "1999-secret")]).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("does not support"), "{body}");
    assert!(!body.contains("1999-secret"), "{body}");
}

#[tokio::test]
async fn a_library_json_rpc_error_gets_a_trace_code() {
    let unknown = json!({ "jsonrpc": "2.0", "id": "abc", "method": "no/such/method" });
    let parse = json!({ "jsonrpc": "2.0", "id": 4, "method": 5 });

    for (request, code) in [(unknown, -32601), (parse, -32600)] {
        let (_, body) = send(request.clone(), &[]).await;

        let reply = message(&body);
        assert_eq!(reply["jsonrpc"], "2.0", "{body}");
        assert_eq!(reply["id"], request["id"], "{body}");
        assert_eq!(reply["error"]["code"], code, "{body}");
        assert!(reply["error"]["message"].is_string(), "{body}");
        let trace_id = reply["error"]["data"]["trace_id"].as_str().unwrap();
        assert_eq!(trace_id.len(), 32);
    }
}

#[tokio::test]
async fn a_header_mismatch_error_gets_a_trace_code() {
    let initialize = json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": { "name": "t", "version": "1" } } });
    let twice = [("mcp-protocol-version", "2025-06-18"); 2];

    let (status, body) = send(initialize, &twice).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let reply = message(&body);
    assert_eq!(reply["error"]["code"], -32020, "{body}");
    assert!(reply["error"]["data"]["trace_id"].is_string(), "{body}");
}

#[tokio::test]
async fn an_unknown_method_error_says_what_is_wrong() {
    let read = json!({ "uri": "file:///a" });
    for (method, params) in [("no/such/method", json!({})), ("resources/read", read)] {
        let request = json!({ "jsonrpc": "2.0", "id": 5, "method": method, "params": params });

        let (_, body) = send(request, &[]).await;

        let error = &message(&body)["error"];
        assert_eq!(error["code"], -32601, "{body}");
        assert_eq!(error["message"], format!("Method not found: {method}"));
    }
}
