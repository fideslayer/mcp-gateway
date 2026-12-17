use axum::http::StatusCode;
use serde_json::json;

use super::initialize_test_support::{initialize_request, rpc_message, send};

const LISTED_VERSIONS: [&str; 3] = ["2025-06-18", "2025-11-25", "2026-07-28"];

#[tokio::test]
async fn initialize_negotiates_a_listed_2025_protocol_version() {
    for requested in ["2025-06-18", "2025-11-25"] {
        let response = send(&initialize_request(requested), None).await;

        assert_eq!(response.status(), StatusCode::OK, "{requested}");
        let message = rpc_message(response).await;
        assert!(message["error"].is_null(), "{requested}: {message}");
        assert_eq!(message["result"]["protocolVersion"], requested);
        assert!(message["result"]["capabilities"]["tools"].is_object());
    }
}

#[tokio::test]
async fn initialize_with_an_unknown_version_negotiates_a_listed_version() {
    let response = send(&initialize_request("1999-01-01"), None).await;

    assert_eq!(response.status(), StatusCode::OK);
    let message = rpc_message(response).await;
    assert!(message["error"].is_null(), "{message}");
    let negotiated = message["result"]["protocolVersion"].as_str().unwrap();
    assert!(LISTED_VERSIONS.contains(&negotiated), "{negotiated}");
}

#[tokio::test]
async fn unknown_protocol_version_header_is_rejected() {
    let body = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });

    let response = send(&body, Some("1999-01-01")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn tools_list_is_served_after_a_2025_initialize() {
    let init = send(&initialize_request("2025-06-18"), None).await;
    assert_eq!(
        rpc_message(init).await["result"]["protocolVersion"],
        "2025-06-18"
    );

    let body = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" });
    let response = send(&body, Some("2025-06-18")).await;

    assert_eq!(response.status(), StatusCode::OK);
    let message = rpc_message(response).await;
    assert!(message["result"]["tools"].is_array(), "{message}");
}
