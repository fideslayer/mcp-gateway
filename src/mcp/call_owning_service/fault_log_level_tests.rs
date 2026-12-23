use http::request::{Parts, Request};
use reqwest::StatusCode;
use serde_json::json;

use super::{
    owning_service_could_not_be_reached, owning_service_rejected_request,
    signed_service_identity_headers_could_not_be_created,
};
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::mcp::{
    available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
    call_owning_service::create_service_identity_assertion::ServiceIdentityAssertionError,
};

/// Runs `call` with a log subscriber and returns the text it logged.
fn logs_of(call: impl FnOnce()) -> String {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, call);
    logs.contents()
}

fn parts() -> Parts {
    Request::new(()).into_parts().0
}

#[test]
fn signing_failure_logs_at_error() {
    let logs = logs_of(|| {
        signed_service_identity_headers_could_not_be_created(
            &ServiceIdentityAssertionError::Clock,
            &parts(),
        );
    });

    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(!logs.contains(" WARN "), "{logs}");
}

#[tokio::test]
async fn unreachable_owning_service_logs_at_error() {
    // Port 0 cannot be connected, so the send fails in the transport.
    let error = reqwest::Client::new()
        .get("http://127.0.0.1:0")
        .send()
        .await
        .unwrap_err();
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let logs = logs_of(|| {
        owning_service_could_not_be_reached(&tool, &error, &parts());
    });

    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(!logs.contains(" WARN "), "{logs}");
}

#[test]
fn owning_service_401_logs_at_error() {
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let logs = logs_of(|| {
        owning_service_rejected_request(&tool, StatusCode::UNAUTHORIZED, &json!({}), &parts());
    });

    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(!logs.contains(" WARN "), "{logs}");
}

#[test]
fn owning_service_5xx_logs_at_error_and_4xx_at_warn() {
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let server_error = logs_of(|| {
        owning_service_rejected_request(&tool, StatusCode::BAD_GATEWAY, &json!({}), &parts());
    });
    let client_error = logs_of(|| {
        owning_service_rejected_request(&tool, StatusCode::BAD_REQUEST, &json!({}), &parts());
    });

    assert!(server_error.contains(" ERROR "), "{server_error}");
    assert!(!server_error.contains(" WARN "), "{server_error}");
    assert!(client_error.contains(" WARN "), "{client_error}");
    assert!(!client_error.contains(" ERROR "), "{client_error}");
}
