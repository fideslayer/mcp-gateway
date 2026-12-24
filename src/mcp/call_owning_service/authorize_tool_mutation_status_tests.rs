use std::future::IntoFuture;

use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};
use http::request::Request;
use opentelemetry::trace::{Status, TracerProvider as _};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use tracing_subscriber::layer::SubscriberExt;

use super::authorize_tool_mutation::authorize_tool_mutation;
use crate::{
    auth::log_buffer_test_support::LogBuffer, gateway_request_trace::GatewayRequestSpan,
    mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
};

/// Runs one mutation check while Auth Service answers `status`. A redirect points at an
/// answer that allows. Returns the denial text (or ""), the logs and the request span.
async fn check_status(status: StatusCode) -> (String, String, Status, String) {
    let app = Router::new()
        .route(
            "/v1/authorize",
            post(move || async move { (status, [("location", "/allow")]) }),
        )
        .route("/allow", get(|| async { r#"{"allow":true}"# }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = super::call_owning_service_test_support::config();
    config.auth_service_url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let logs = LogBuffer::default();
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let writer = tracing_subscriber::fmt::layer()
        .with_writer(logs.clone())
        .with_ansi(false);
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")))
        .with(writer);
    let _guard = tracing::subscriber::set_default(subscriber);
    // Not entered, as for a handler that rmcp runs on a spawned task.
    let span = tracing::info_span!(
        "request",
        otel.status_code = tracing::field::Empty,
        otel.status_description = tracing::field::Empty,
    );
    let mut parts = Request::builder()
        .header("authorization", "Bearer test-token")
        .body(())
        .unwrap()
        .into_parts()
        .0;
    parts.extensions.insert(GatewayRequestSpan(span));
    let result = authorize_tool_mutation(
        &mutating_available_mcp_tool("http://registry.test".into()),
        Some("workspace_456"),
        &parts,
        &crate::trusted_http_client::build().unwrap(),
        &config,
    )
    .await;
    server.abort();
    drop(parts);
    let text = result.map_or_else(|denial| denial.to_string(), |()| String::new());
    let exported = exporter.get_finished_spans().unwrap().remove(0);
    let trace_id = exported.span_context.trace_id().to_string();
    (text, logs.contents(), exported.status, trace_id)
}

#[tokio::test]
async fn an_undocumented_authorize_status_is_our_fault_and_allows_nothing() {
    for status in [301, 302, 307, 400, 403, 404, 411, 422, 503] {
        let code = StatusCode::from_u16(status).unwrap();
        let (text, logs, span, trace_id) = check_status(code).await;
        assert!(
            text.contains("Authorization service unavailable"),
            "{status}: {text}"
        );
        assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
        assert!(logs.contains(&format!("Status({status})")), "{logs}");
        assert!(logs.contains(&format!("trace_code={trace_id}")), "{logs}");
        assert_eq!(
            span,
            Status::error("Auth Service request failed"),
            "{status}"
        );
    }
}

#[tokio::test]
async fn a_401_authorize_answer_is_a_denial() {
    let (text, logs, span, _) = check_status(StatusCode::UNAUTHORIZED).await;
    assert!(text.contains("Mutation authorization denied"), "{text}");
    assert!(!logs.contains("WARN"), "{logs}");
    assert_eq!(span, Status::Unset);
}
