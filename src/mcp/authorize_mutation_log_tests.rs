use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};

use super::{authorization_request, authorize};
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::auth_service_outage::AuthServiceOutage;
use crate::gateway_observability::trace_tests::{assert_callers_trace, run};
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool;

/// A fake Auth Service that answers every call with `status`. `None` leaves the port closed.
async fn start(status: Option<StatusCode>) -> String {
    let Some(status) = status else {
        return "http://127.0.0.1:0".to_string();
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route(
        "/v1/authorize",
        post(move || async move { (status, "secret-body") }),
    );
    tokio::spawn(axum::serve(listener, app).into_future());
    format!("http://{address}")
}

/// Runs one authorize call and returns the result and the captured logs.
async fn authorize_against(
    status: Option<StatusCode>,
) -> (Result<bool, AuthServiceOutage>, String) {
    let url = start(status).await;
    let tool = mutating_available_mcp_tool("http://registry.test".into());
    let request = authorization_request(&tool, "workspace_456");
    let bearer = http::HeaderValue::from_static("Bearer caller-token");
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let client = reqwest::Client::new();
    let result = authorize(&client, &url, "test-service-key", &bearer, &request).await;
    (result, logs.contents())
}

fn assert_no_secrets(logs: &str) {
    assert!(!logs.contains("caller-token"), "{logs}");
    assert!(!logs.contains("test-service-key"), "{logs}");
    assert!(!logs.contains("secret-body"), "{logs}");
}

#[tokio::test]
async fn the_authorize_call_carries_the_trace_of_the_current_span() {
    let tool = mutating_available_mcp_tool("http://registry.test".into());
    let request = authorization_request(&tool, "workspace_456");
    let bearer = http::HeaderValue::from_static("Bearer caller-token");
    let call = |url: String| async move {
        authorize(&reqwest::Client::new(), &url, "key", &bearer, &request).await
    };
    let (result, (traceparent, has_tracestate)) = run(call).await;
    assert_eq!(result, Ok(true));
    assert_callers_trace(&traceparent, has_tracestate);
}

/// An outage is returned, not logged here: `authorize_tool_mutation` logs it once.
#[tokio::test]
async fn an_outage_is_returned_with_its_cause() {
    let cases = [
        (None, AuthServiceOutage::Transport("connect")),
        (
            Some(StatusCode::SERVICE_UNAVAILABLE),
            AuthServiceOutage::Status(503),
        ),
        (
            Some(StatusCode::OK),
            AuthServiceOutage::Unreadable("decode"),
        ),
    ];
    for (status, outage) in cases {
        let (result, logs) = authorize_against(status).await;
        assert_eq!(result, Err(outage));
        assert_eq!(logs.matches("ERROR").count(), 0, "{logs}");
    }
}

#[tokio::test]
async fn unauthorized_status_is_a_denial_that_logs_error_with_status() {
    let (result, logs) = authorize_against(Some(StatusCode::UNAUTHORIZED)).await;
    assert_eq!(result, Ok(false));
    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert_eq!(logs.matches("WARN").count(), 0, "{logs}");
    assert!(logs.contains("call=\"authorize\""), "{logs}");
    assert!(logs.contains("status=401"), "{logs}");
    assert_no_secrets(&logs);
}
