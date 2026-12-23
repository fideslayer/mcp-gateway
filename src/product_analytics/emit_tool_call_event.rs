use crate::trusted_http_client::transport_error_kind;
use http::HeaderMap;
use std::time::Duration;

use serde_json::Value;
use tracing::Instrument;

use super::tool_call_event::{ToolCallEvent, plan_tool_call_event};
use crate::gateway_configuration::PostHogConfiguration;

const CAPTURE_TIMEOUT: Duration = Duration::from_secs(2);

/// Fire-and-forget: the tool call never waits for, or fails because of, PostHog.
pub(crate) fn emit_tool_call_event(
    client: &reqwest::Client,
    config: Option<&PostHogConfiguration>,
    event: &ToolCallEvent,
) {
    let timestamp = event.started_at.to_rfc3339();
    let Some((url, payload)) = plan_tool_call_event(config, event, &timestamp) else {
        return;
    };
    let client = client.clone();
    // Detached capture tasks are dropped at shutdown, which is acceptable for analytics.
    tokio::spawn(async move { capture(&client, &url, &payload).await }.in_current_span());
}

async fn capture(client: &reqwest::Client, url: &str, payload: &Value) {
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    let result = client
        .post(url)
        .headers(trace_headers)
        .timeout(CAPTURE_TIMEOUT)
        .json(payload)
        .send()
        .await;
    match result {
        Ok(response) if response.status().is_success() => {}
        Ok(response) => tracing::warn!(status = %response.status(), "posthog capture rejected"),
        Err(error) => {
            tracing::warn!(reason = %transport_error_kind(&error), "posthog capture failed")
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        future::IntoFuture,
        sync::{Arc, Mutex},
    };

    use axum::{Router, http::HeaderMap, routing::post};
    use opentelemetry::{
        global,
        trace::{TraceContextExt, TracerProvider as _},
    };
    use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
    use tracing::Instrument;
    use tracing_opentelemetry::OpenTelemetrySpanExt;
    use tracing_subscriber::layer::SubscriberExt;

    use super::capture;

    #[tokio::test]
    async fn the_capture_carries_the_trace_of_the_tool_call() {
        global::set_text_map_propagator(TraceContextPropagator::new());
        let provider = SdkTracerProvider::builder().build();
        let subscriber = tracing_subscriber::registry()
            .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
        let _subscriber = tracing::subscriber::set_default(subscriber);
        let seen = Arc::new(Mutex::new(None));
        let captured = seen.clone();
        let app = Router::new().route(
            "/capture",
            post(move |headers: HeaderMap| async move {
                *captured.lock().unwrap() = headers
                    .get("traceparent")
                    .map(|value| value.to_str().unwrap().to_owned());
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/capture", listener.local_addr().unwrap());
        tokio::spawn(axum::serve(listener, app).into_future());
        let span = tracing::info_span!("request");
        let trace_id = span.context().span().span_context().trace_id();

        capture(&reqwest::Client::new(), &url, &serde_json::json!({}))
            .instrument(span)
            .await;

        let header = seen.lock().unwrap().take().unwrap();
        assert!(header.starts_with(&format!("00-{trace_id}-")), "{header}");
    }
}
