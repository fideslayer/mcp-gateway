use super::*;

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
