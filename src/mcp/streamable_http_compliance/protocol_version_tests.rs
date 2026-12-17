use super::*;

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
