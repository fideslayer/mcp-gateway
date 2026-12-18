use super::*;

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
