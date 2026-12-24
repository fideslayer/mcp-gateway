use std::{future::IntoFuture, sync::Arc};

use axum::{Router, body::Body, extract::Request, http::HeaderMap, routing::post};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use serde_json::json;
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use super::router_trace_app::router_with_writer;
use crate::{
    gateway_observability::trace_tests::assert_callers_trace,
    gateway_request_trace::trace_gateway_requests,
};

/// A tool call through the production router, with a caller traceparent and a mock Auth Service.
#[tokio::test]
async fn the_authorize_call_of_a_tool_call_carries_the_callers_trace() {
    let seen = Arc::new(std::sync::Mutex::new(None::<HeaderMap>));
    let recorded = seen.clone();
    let auth = Router::new().route(
        "/v1/authorize",
        post(move |headers: HeaderMap| async move {
            *recorded.lock().unwrap() = Some(headers);
            r#"{"allow":true}"#
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(axum::serve(listener, auth).into_future());
    let app = router_with_writer(url);
    let app = trace_gateway_requests(app);
    opentelemetry::global::set_text_map_propagator(TraceContextPropagator::new());
    let provider = SdkTracerProvider::builder().build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
    let _subscriber = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "registry__archive_workspace", "arguments": {"workspace_id": "workspace_456"}}});
    let request = Request::post("/mcp")
        .header("host", "localhost")
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .header("authorization", "Bearer test-token")
        .header(
            "traceparent",
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        )
        .body(Body::from(body.to_string()))
        .unwrap();
    // Read the whole reply: the authorize call is finished before it ends.
    let reply = app.oneshot(request).await.unwrap();
    axum::body::to_bytes(reply.into_body(), 100_000)
        .await
        .unwrap();
    server.abort();
    let headers = seen
        .lock()
        .unwrap()
        .take()
        .expect("authorize was not called");
    let traceparent = headers["traceparent"].to_str().unwrap();
    assert_callers_trace(traceparent, headers.contains_key("tracestate"));
}
