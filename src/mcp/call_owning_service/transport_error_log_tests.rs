use std::sync::Arc;

use http::request::Request;
use serde_json::json;

use super::{downstream_error_summary, rejected_request_message};
use crate::auth::{AuthenticatedMcpPrincipal, log_buffer_test_support::LogBuffer};
use crate::mcp::{
    AppState, McpGateway,
    available_mcp_tool_catalog::{
        AvailableMcpToolCatalog,
        available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
    },
    call_owning_service::call_owning_service_test_support::config,
};

#[tokio::test]
async fn a_failed_call_never_logs_or_returns_the_request_query() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let gateway = McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config: config(),
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::default(),
    }));
    let mut request = Request::new(());
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: Some("workspace_456".into()),
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec!["read".into()],
    });

    // Port 1 refuses the connection, so the call fails in the transport.
    let error = gateway
        .call_owning_service(
            &read_only_available_mcp_tool("http://127.0.0.1:1".into()),
            json!({ "workspace_id": "workspace_456", "query": { "sig": "fake-signature" } }),
            &request.into_parts().0,
        )
        .await
        .unwrap_err();

    let logs = logs.contents();
    assert!(logs.contains("reason=connect"), "{logs}");
    assert!(logs.contains("tool=test__read"), "{logs}");
    assert!(logs.contains("trace_code="), "{logs}");
    assert!(!logs.contains("fake-signature"), "{logs}");
    assert!(!format!("{error:?}").contains("fake-signature"));
}

#[test]
fn names_status_and_downstream_error_in_rejection_message() {
    assert_eq!(
        rejected_request_message(
            reqwest::StatusCode::BAD_REQUEST,
            &serde_json::json!({ "error": "only a ready local_agent Run accepts a submitted result" }),
        ),
        "Service request failed (HTTP 400): only a ready local_agent Run accepts a submitted result"
    );
    assert_eq!(
        rejected_request_message(reqwest::StatusCode::UNAUTHORIZED, &serde_json::json!({})),
        "Service request failed (HTTP 401). The service failed, and the fault is on our side."
    );
}

#[test]
fn hides_service_text_of_our_faults_but_not_of_caller_faults() {
    let body = serde_json::json!({ "error": "internal detail" });
    let server = rejected_request_message(reqwest::StatusCode::INTERNAL_SERVER_ERROR, &body);
    assert!(!server.contains("internal detail"), "{server}");
    let unauthorized = rejected_request_message(reqwest::StatusCode::UNAUTHORIZED, &body);
    assert!(!unauthorized.contains("internal detail"), "{unauthorized}");
    let caller = rejected_request_message(reqwest::StatusCode::BAD_REQUEST, &body);
    assert!(caller.contains("internal detail"), "{caller}");
}

#[test]
fn summarizes_only_structured_downstream_error_messages() {
    assert_eq!(
        downstream_error_summary(&serde_json::json!({ "error": "invalid   environment" })),
        Some("invalid environment".into())
    );
    assert_eq!(
        downstream_error_summary(&serde_json::json!({ "detail": "ignored" })),
        None
    );
}
