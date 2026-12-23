use http::request::Request;
use reqwest::StatusCode;
use serde_json::json;

use super::map_owning_service_failure_to_mcp_error::owning_service_rejected_request;
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

/// Rejects a call whose owning service answered `body` and returns the text it logged.
fn rejection_logs(body: &serde_json::Value) -> String {
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let parts = Request::new(()).into_parts().0;
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        owning_service_rejected_request(&tool, StatusCode::BAD_REQUEST, body, &parts);
    });
    logs.contents()
}

#[test]
fn rejection_logs_the_service_trace_id_not_its_error_text() {
    let logs = rejection_logs(&json!({ "error": "service text", "trace_id": "abc123" }));

    assert!(logs.contains("trace_id=abc123"), "{logs}");
    assert!(!logs.contains("service text"), "{logs}");
}

#[test]
fn rejection_without_trace_id_logs_it_as_missing() {
    let logs = rejection_logs(&json!({ "error": "service text" }));

    assert!(logs.contains("trace_id=missing"), "{logs}");
    assert!(!logs.contains("service text"), "{logs}");
}
