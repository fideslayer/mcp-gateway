use http::request::Request;
use opentelemetry::trace::{TraceContextExt, TracerProvider as _};
use opentelemetry_sdk::trace::SdkTracerProvider;
use reqwest::StatusCode;
use serde_json::json;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{
    log_refused_path_parameter::log_refused_path_parameter,
    map_owning_service_failure_to_tool_error::owning_service_rejected_request,
};
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::gateway_request_trace::GatewayRequestSpan;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

/// Rejects a call in a request span with a real trace id. Returns the logged text and that id.
fn rejection_logs(body: &serde_json::Value) -> (String, String) {
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let provider = SdkTracerProvider::builder().build();
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")))
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(logs.clone())
                .with_ansi(false),
        );
    let trace_code = tracing::subscriber::with_default(subscriber, || {
        let span = tracing::info_span!("request");
        let trace_code = span.context().span().span_context().trace_id().to_string();
        let mut parts = Request::new(()).into_parts().0;
        parts.extensions.insert(GatewayRequestSpan(span.clone()));
        let _entered = span.enter();
        owning_service_rejected_request(&tool, StatusCode::BAD_REQUEST, body, &parts);
        trace_code
    });
    (logs.contents(), trace_code)
}

#[test]
fn rejection_logs_the_gateway_trace_code_without_the_service_error_text() {
    let (logs, trace_code) =
        rejection_logs(&json!({ "error": "service text", "trace_id": "abc123" }));

    assert!(!logs.contains("service text"), "{logs}");
    assert!(logs.contains(&format!("trace_code={trace_code}")), "{logs}");
    assert!(!logs.contains("abc123"), "{logs}");
    assert!(!logs.contains("trace_id="), "{logs}");
}

#[test]
fn refused_path_parameter_is_logged_by_name_without_its_value() {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = "/items/{id}".into();
    let arguments =
        serde_json::from_value(json!({ "path": { "id": { "sig": "fake-value" } } })).unwrap();
    let error = super::build_owning_service_request::endpoint(&tool, &arguments).unwrap_err();
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let parts = Request::new(()).into_parts().0;
        log_refused_path_parameter(&tool, error, &parts);
    });
    let logs = logs.contents();

    assert!(logs.contains("path parameter refused"), "{logs}");
    assert!(logs.contains("tool=test__read"), "{logs}");
    assert!(
        logs.contains("Path parameter value cannot be used: id."),
        "{logs}"
    );
    assert!(!logs.contains("fake-value"), "{logs}");
}
