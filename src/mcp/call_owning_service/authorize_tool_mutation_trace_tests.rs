use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};
use http::request::Request;
use opentelemetry::{propagation::TextMapPropagator, trace::TracerProvider as _};
use opentelemetry_http::HeaderExtractor;
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{authorize_tool_mutation::authorize_tool_mutation, call_owning_service_test_support};
use crate::{
    auth::log_buffer_test_support::LogBuffer,
    gateway_observability::trace_tests::{assert_callers_trace, run},
    gateway_request_trace::GatewayRequestSpan,
    mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
};

const CALLER_TRACE_ID: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// Request parts as the gateway holds them: the bearer token and the inbound request span.
fn parts_with(span: &tracing::Span) -> http::request::Parts {
    let mut parts = Request::builder()
        .header("authorization", "Bearer test-token")
        .body(())
        .unwrap()
        .into_parts()
        .0;
    parts.extensions.insert(GatewayRequestSpan(span.clone()));
    parts
}

fn caller_context() -> opentelemetry::Context {
    let mut headers = http::HeaderMap::new();
    let parent = format!("00-{CALLER_TRACE_ID}-00f067aa0ba902b7-01");
    headers.insert("traceparent", parent.parse().unwrap());
    TraceContextPropagator::new().extract(&HeaderExtractor(&headers))
}

/// The spawned task holds no span, as an rmcp handler task does.
async fn authorize_on_spawned_task(url: String, parts: http::request::Parts) -> Result<(), String> {
    let mut config = call_owning_service_test_support::config();
    config.auth_service_url = url;
    let tool = mutating_available_mcp_tool("http://registry.test".into());
    tokio::spawn(async move {
        let client = reqwest::Client::new();
        authorize_tool_mutation(&tool, Some("workspace_456"), &parts, &client, &config).await
    })
    .await
    .unwrap()
    .map_err(|denial| denial.to_string())
}

#[tokio::test]
async fn the_owning_authorize_call_carries_the_callers_trace_from_a_spawned_task() {
    let (result, (traceparent, has_tracestate)) = run(|url| async move {
        let parts = parts_with(&tracing::Span::current());
        authorize_on_spawned_task(url, parts).await
    })
    .await;
    assert_eq!(result, Ok(()));
    assert_callers_trace(&traceparent, has_tracestate);
}

#[tokio::test]
async fn an_unauthorized_authorize_log_carries_the_callers_trace_code() {
    let provider = SdkTracerProvider::builder().build();
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")))
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(logs.clone())
                .with_ansi(false),
        );
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = Router::new().route("/v1/authorize", post(|| async { StatusCode::UNAUTHORIZED }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let span = tracing::info_span!("request");
    span.set_parent(caller_context()).unwrap();
    let result = authorize_on_spawned_task(format!("http://{address}"), parts_with(&span)).await;
    server.abort();
    assert!(result.is_err());
    assert!(
        logs.contents().contains(CALLER_TRACE_ID),
        "{}",
        logs.contents()
    );
}
