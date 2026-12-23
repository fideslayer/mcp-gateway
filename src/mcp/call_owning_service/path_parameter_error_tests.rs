use http::request::Request;
use opentelemetry::{propagation::TextMapPropagator, trace::TracerProvider as _};
use opentelemetry_http::HeaderExtractor;
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{build_owning_service_request::endpoint, path_parameter_error::PathParameterError};
use crate::{
    auth::log_buffer_test_support::LogBuffer,
    gateway_request_trace::GatewayRequestSpan,
    mcp::available_mcp_tool_catalog::{
        AvailableMcpTool, available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
    },
};

const TRACE_ID: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

fn tool() -> AvailableMcpTool {
    read_only_available_mcp_tool("https://registry.example".into())
}

/// Runs `call` under a request span with a known trace id, and returns the output and the log text.
fn traced<T>(call: impl FnOnce(&http::request::Parts) -> T) -> (T, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish()
        .with(
            tracing_opentelemetry::layer()
                .with_tracer(SdkTracerProvider::builder().build().tracer("test")),
        );
    let output = tracing::subscriber::with_default(subscriber, || {
        let span = tracing::info_span!("request");
        let mut headers = http::HeaderMap::new();
        headers.insert(
            "traceparent",
            format!("00-{TRACE_ID}-00f067aa0ba902b7-01")
                .parse()
                .unwrap(),
        );
        span.set_parent(TraceContextPropagator::new().extract(&HeaderExtractor(&headers)))
            .unwrap();
        let mut parts = Request::new(()).into_parts().0;
        parts.extensions.insert(GatewayRequestSpan(span.clone()));
        let _entered = span.enter();
        call(&parts)
    });
    (output, logs.contents())
}

#[test]
fn message_names_parameter_rule_next_step_and_trace_code() {
    let (error, _) =
        traced(|parts| PathParameterError::Missing("id".into()).to_mcp_error(&tool(), parts));
    const MESSAGE: &str = "Required path parameter missing: id. Add it to `path` and call again.";
    assert_eq!(error.message, format!("{MESSAGE} (trace code: {TRACE_ID})"));
}

#[test]
fn message_has_no_trace_code_without_a_request_span() {
    let parts = Request::new(()).into_parts().0;
    let error = PathParameterError::Empty("id".into()).to_mcp_error(&tool(), &parts);
    assert_eq!(
        error.message,
        "Invalid path parameter: id. The value is empty. Send a non-empty value and call again."
    );
}

#[test]
fn rejection_log_names_parameter_and_rule_but_not_the_value() {
    let mut tool = tool();
    tool.path = "/items/{id}".into();
    let arguments = serde_json::json!({ "path": { "id": "secret-value\t" } })
        .as_object()
        .cloned()
        .unwrap();
    let (_, logs) = traced(|parts| {
        let error = endpoint(&tool, &arguments).unwrap_err();
        error.to_mcp_error(&tool, parts)
    });
    assert!(logs.contains(" WARN "), "{logs}");
    assert!(logs.contains("tool=test__read"), "{logs}");
    assert!(logs.contains("parameter=id"), "{logs}");
    assert!(logs.contains("rule=line_break_or_tab"), "{logs}");
    assert!(logs.contains(&format!("trace_code={TRACE_ID}")), "{logs}");
    assert!(!logs.contains("secret-value"), "{logs}");
}

#[test]
fn encoding_failure_logs_at_error_and_is_internal() {
    let (error, logs) =
        traced(|parts| PathParameterError::Encoding("id".into()).to_mcp_error(&tool(), parts));
    assert_eq!(error.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(logs.contains("rule=encoding"), "{logs}");
}
