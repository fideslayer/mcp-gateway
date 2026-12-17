use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode, header::ACCEPT},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{auth::AuthenticatedMcpPrincipal, main_tests::test_state, mcp::mcp_routes};

const ACCEPT_BOTH: &str = "application/json, text/event-stream";

fn mcp_app() -> Router {
    mcp_routes::<()>(test_state(), vec!["localhost".to_owned()], vec![])
}

fn principal() -> AuthenticatedMcpPrincipal {
    AuthenticatedMcpPrincipal {
        subject: "compliance-test-user".into(),
        workspace_id: None,
        workspace_ids: vec![],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    }
}

async fn send(request: Request<Body>) -> Response<Body> {
    mcp_app().oneshot(request).await.unwrap()
}

fn post_request(body: &str, headers: &[(&str, &str)]) -> Request<Body> {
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

async fn post_json(body: Value) -> Response<Body> {
    send(post_request(&body.to_string(), &[])).await
}

async fn body_text(response: Response<Body>) -> String {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Returns the JSON-RPC message from either an `application/json` or an SSE response.
async fn rpc_message(response: Response<Body>) -> Value {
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

fn initialize_request(id: u64, protocol_version: &str) -> Value {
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

#[tokio::test]
async fn initialize_returns_protocol_version_and_capabilities() {
    let response = post_json(initialize_request(1, "2025-06-18")).await;

    assert_eq!(response.status(), StatusCode::OK);
    let message = rpc_message(response).await;
    assert_eq!(message["jsonrpc"], "2.0");
    assert_eq!(message["id"], 1);
    assert!(message["result"]["protocolVersion"].is_string());
    assert!(message["result"]["capabilities"].is_object());
    assert!(message["result"]["serverInfo"].is_object());
}

#[tokio::test]
async fn post_without_sse_in_accept_is_not_acceptable() {
    let request = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, "application/json")
        .header("content-type", "application/json")
        .body(Body::from(initialize_request(1, "2025-06-18").to_string()))
        .unwrap();

    assert_eq!(send(request).await.status(), StatusCode::NOT_ACCEPTABLE);
}

#[tokio::test]
async fn post_with_non_json_content_type_is_rejected() {
    let request = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, ACCEPT_BOTH)
        .header("content-type", "text/plain")
        .body(Body::from(initialize_request(1, "2025-06-18").to_string()))
        .unwrap();

    assert_eq!(
        send(request).await.status(),
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
}

#[tokio::test]
async fn client_notification_is_accepted_with_no_body() {
    let notification = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });

    let response = post_json(notification).await;

    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert!(body_text(response).await.is_empty());
}

#[tokio::test]
async fn get_without_an_sse_session_is_method_not_allowed() {
    let request = Request::get("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, "text/event-stream")
        .body(Body::empty())
        .unwrap();

    let response = send(request).await;

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(response.headers()["allow"], "POST");
}

#[tokio::test]
async fn malformed_json_gets_a_json_rpc_parse_error() {
    let response = send(post_request("{not json", &[])).await;

    let message = rpc_message(response).await;
    assert_eq!(message["jsonrpc"], "2.0");
    assert_eq!(message["error"]["code"], -32700);
    assert!(message["id"].is_null());
}

#[tokio::test]
async fn structurally_invalid_json_rpc_gets_an_invalid_request_error() {
    let response = post_json(json!({ "id": 7, "params": {} })).await;

    let message = rpc_message(response).await;
    assert_eq!(message["error"]["code"], -32600);
    assert_eq!(message["id"], 7);
}

#[tokio::test]
async fn invalid_request_with_a_non_scalar_id_answers_with_a_null_id() {
    let response = post_json(json!({ "id": { "nested": true }, "params": {} })).await;

    let message = rpc_message(response).await;
    assert_eq!(message["error"]["code"], -32600);
    assert!(message["id"].is_null());
}

#[tokio::test]
async fn unknown_method_gets_a_method_not_found_error_with_the_request_id() {
    let response = post_json(json!({
        "jsonrpc": "2.0",
        "id": "abc",
        "method": "no/such/method",
    }))
    .await;

    let message = rpc_message(response).await;
    assert_eq!(message["error"]["code"], -32601);
    assert_eq!(message["id"], "abc");
}

#[tokio::test]
async fn unsupported_mcp_protocol_version_header_is_rejected() {
    let response = send(post_request(
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }).to_string(),
        &[("mcp-protocol-version", "1999-01-01")],
    ))
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn follow_up_request_with_a_known_protocol_version_header_is_served() {
    let response = send(post_request(
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }).to_string(),
        &[("mcp-protocol-version", "2025-06-18")],
    ))
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let message = rpc_message(response).await;
    assert!(message["result"]["tools"].is_array());
}

#[tokio::test]
async fn follow_up_request_without_a_protocol_version_header_is_served() {
    let response = post_json(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" })).await;

    assert_eq!(response.status(), StatusCode::OK);
    let message = rpc_message(response).await;
    assert!(message["result"]["tools"].is_array());
}

#[tokio::test]
async fn production_router_serves_mcp_next_to_the_mcp_relative_metadata_route() {
    let state = test_state();
    let app = crate::gateway_routes()
        .merge(mcp_routes(
            state.clone(),
            vec!["localhost".to_owned()],
            vec![],
        ))
        .with_state(state);

    let metadata = app
        .clone()
        .oneshot(
            Request::get("/mcp/.well-known/oauth-protected-resource")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let mcp = app
        .oneshot(post_request(
            &initialize_request(1, "2025-06-18").to_string(),
            &[],
        ))
        .await
        .unwrap();

    assert_eq!(metadata.status(), StatusCode::OK);
    assert_eq!(mcp.status(), StatusCode::OK);
}
