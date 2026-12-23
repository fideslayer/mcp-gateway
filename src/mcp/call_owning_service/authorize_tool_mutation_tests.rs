use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};
use http::request::Request;

use super::authorize_tool_mutation::authorize_tool_mutation;
use crate::{
    auth::log_buffer_test_support::LogBuffer,
    mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
};

/// Runs one mutation check against `auth_service_url`. Returns the denial text (or "") and the logs.
async fn check_mutation_against(auth_service_url: String) -> (String, String) {
    let mut config = super::call_owning_service_test_support::config();
    config.auth_service_url = auth_service_url;
    let parts = Request::builder()
        .header("authorization", "Bearer test-token")
        .body(())
        .unwrap()
        .into_parts()
        .0;
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let result = authorize_tool_mutation(
        &mutating_available_mcp_tool("http://registry.test".into()),
        Some("workspace_456"),
        &parts,
        &reqwest::Client::new(),
        &config,
    )
    .await;
    let text = match result {
        Ok(()) => String::new(),
        Err(denial) => serde_json::to_string(&*denial).unwrap(),
    };
    (text, logs.contents())
}

#[tokio::test]
async fn an_auth_service_outage_is_not_reported_as_a_denial_and_logs_one_error() {
    let cases = [
        (StatusCode::SERVICE_UNAVAILABLE, "status=503"),
        (StatusCode::OK, "reason=\"decode\" status=200"),
    ];
    for (status, cause) in cases {
        let answer = move || async move { (status, "secret-body") };
        let app = Router::new().route("/v1/authorize", post(answer));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(axum::serve(listener, app).into_future());
        let (text, logs) = check_mutation_against(format!("http://{address}")).await;
        server.abort();

        assert!(text.contains("Authorization service unavailable"), "{text}");
        assert!(!text.contains("denied"), "{text}");
        assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
        assert!(logs.contains(cause), "{logs}");
        assert!(!logs.contains("secret-body"), "{logs}");
        assert!(!logs.contains("test-token"), "{logs}");
    }
}

#[tokio::test]
async fn logs_the_authorization_failure_cause_once_with_the_trace_code() {
    // Port 1 refuses the connection, so the authorize call fails in the transport.
    let (_, logs) = check_mutation_against("http://127.0.0.1:1".into()).await;

    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert!(logs.contains("call=\"authorize\""), "{logs}");
    assert!(logs.contains("reason=\"connect\""), "{logs}");
    assert!(logs.contains("cause=Transport(\"connect\")"), "{logs}");
    assert!(!logs.contains("trace_code"), "{logs}");
    assert!(!logs.contains("127.0.0.1"), "{logs}");
}
