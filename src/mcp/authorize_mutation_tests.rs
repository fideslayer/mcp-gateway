use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Json, Router, http::HeaderMap, routing::post};
use opentelemetry::{
    global,
    trace::{TraceContextExt, TracerProvider as _},
};
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use serde_json::json;
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{
    authorize_mutation::{authorization_request, authorize},
    available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
};

#[test]
fn maps_a_generated_mutation_to_an_explicit_authorization_request() {
    let request = authorization_request(
        &mutating_available_mcp_tool("http://registry.test".into()),
        "workspace_456",
    );

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "action": "write",
            "resource": {
                "resource_type": "test",
                "resource_id": "test__write",
                "workspace_id": "workspace_456"
            }
        })
    );
}

#[test]
fn maps_delete_operations_to_delete_authorization_actions() {
    let mut tool = mutating_available_mcp_tool("http://registry.test".into());
    tool.method = reqwest::Method::DELETE;

    assert_eq!(
        authorization_request(&tool, "workspace_456").action,
        "delete"
    );
}

#[tokio::test]
async fn the_authorize_call_carries_the_trace_of_the_current_span() {
    global::set_text_map_propagator(TraceContextPropagator::new());
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/v1/authorize",
        post(move |headers: HeaderMap| async move {
            *captured.lock().unwrap() = headers.get("traceparent").cloned();
            Json(json!({ "allow": true }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());
    let span = tracing::info_span!("request");
    let trace_id = span.context().span().span_context().trace_id();

    let tool = mutating_available_mcp_tool(base_url.clone());
    let allowed = authorize(
        &reqwest::Client::new(),
        &base_url,
        "key",
        &http::HeaderValue::from_static("Bearer caller-token"),
        &authorization_request(&tool, "workspace_456"),
    )
    .instrument(span)
    .await;

    assert_eq!(allowed, Ok(true));
    let header = seen.lock().unwrap().take().unwrap();
    let header = header.to_str().unwrap();
    assert!(header.starts_with(&format!("00-{trace_id}-")), "{header}");
}
