use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Router, routing::post};
use opentelemetry::{
    global,
    trace::{TraceContextExt, TracerProvider as _},
};
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{
    super::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
    authorize_tool_mutation::authorize_tool_mutation,
    call_owning_service_test_support::{capture, config},
};
use crate::gateway_request_trace::GatewayRequestSpan;

#[tokio::test]
async fn the_authorize_call_continues_the_request_trace_from_a_spawned_task() {
    global::set_text_map_propagator(TraceContextPropagator::new());
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/v1/authorize", post(capture))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = config();
    config.auth_service_url = format!("http://{}", listener.local_addr().unwrap());
    let tool = mutating_available_mcp_tool(config.auth_service_url.clone());
    tokio::spawn(axum::serve(listener, app).into_future());
    // Like a rmcp task: the request span is in the request extensions, but it is not current.
    let span = tracing::info_span!("request");
    let trace_id = span.context().span().span_context().trace_id();
    let mut request = http::Request::new(());
    request
        .headers_mut()
        .insert("authorization", "Bearer caller-token".parse().unwrap());
    request.extensions_mut().insert(GatewayRequestSpan(span));

    drop(
        authorize_tool_mutation(
            &tool,
            Some("workspace_456"),
            &request.into_parts().0,
            &reqwest::Client::new(),
            &config,
        )
        .await,
    );

    let headers = captured.lock().unwrap().take().unwrap();
    let traceparent = headers["traceparent"].to_str().unwrap();
    assert!(
        traceparent.starts_with(&format!("00-{trace_id}-")),
        "{traceparent}"
    );
}
