//! The one way to start a call to the Auth Service, so that no call drops the trace.

use http::HeaderMap;
use reqwest::{Client, RequestBuilder};

/// Starts an Auth Service POST that continues the trace of the current span.
pub(crate) fn auth_service_post(
    client: &Client,
    base_url: &str,
    api_key: &str,
    path: &str,
) -> RequestBuilder {
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    client
        .post(format!("{}{path}", base_url.trim_end_matches('/')))
        .header("x-auth-service-key", api_key)
        .headers(trace_headers)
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
    use tracing_opentelemetry::OpenTelemetrySpanExt;
    use tracing_subscriber::layer::SubscriberExt;

    use super::auth_service_post;

    #[tokio::test]
    async fn the_auth_service_call_carries_the_trace_of_the_current_span() {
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
                *captured.lock().unwrap() = headers
                    .get("traceparent")
                    .map(|value| value.to_str().unwrap().to_owned());
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(axum::serve(listener, app).into_future());
        let span = tracing::info_span!("request");
        let trace_id = span.context().span().span_context().trace_id();

        let request = span.in_scope(|| {
            auth_service_post(&reqwest::Client::new(), &base_url, "key", "/v1/authorize")
        });
        request.send().await.unwrap();

        let header = seen.lock().unwrap().take().unwrap();
        assert!(header.starts_with(&format!("00-{trace_id}-")), "{header}");
    }
}
