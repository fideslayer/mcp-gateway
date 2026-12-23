/// Credentials belong only to configured services, never their redirect targets.
pub(crate) fn build() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

/// The one way to start an outgoing call: it continues the trace of the current span.
pub(crate) fn request(
    client: &reqwest::Client,
    method: reqwest::Method,
    url: impl reqwest::IntoUrl,
) -> reqwest::RequestBuilder {
    let mut trace_headers = http::HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    // `tracestate` is free text from the caller, so only `traceparent` leaves the gateway.
    trace_headers.remove("tracestate");
    client.request(method, url).headers(trace_headers)
}

/// A short static name for a transport error. Log this and never the error itself:
/// its `Display` text can contain the full request URL.
pub(crate) fn transport_error_kind(error: &reqwest::Error) -> &'static str {
    if error.is_timeout() {
        "timeout"
    } else if error.is_connect() {
        "connect"
    } else if error.is_body() {
        "body"
    } else if error.is_decode() {
        "decode"
    } else if error.is_builder() {
        "builder"
    } else if error.is_request() {
        "request"
    } else {
        "other"
    }
}

#[cfg(test)]
#[path = "trusted_http_client_tests.rs"]
mod tests;

#[cfg(test)]
pub(crate) mod trace_probe {
    use axum::{Router, http::HeaderMap};
    use opentelemetry::{propagation::TextMapPropagator, trace::TracerProvider as _};
    use opentelemetry_http::HeaderExtractor;
    use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
    use std::{future::IntoFuture, sync::Arc, sync::Mutex};
    use tracing::Instrument;
    use tracing_opentelemetry::OpenTelemetrySpanExt;
    use tracing_subscriber::layer::SubscriberExt;

    /// Runs `call` in a span with a caller context, against a local server that allows all.
    /// Returns the output, the `traceparent` the server got, and whether it got `tracestate`.
    pub(crate) async fn run<F: Future>(
        call: impl FnOnce(String) -> F,
    ) -> (F::Output, (String, bool)) {
        opentelemetry::global::set_text_map_propagator(TraceContextPropagator::new());
        let provider = SdkTracerProvider::builder().build();
        let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
        let _guard = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
        let seen = Arc::new(Mutex::new((String::new(), false)));
        let captured = seen.clone();
        let app = Router::new().fallback(move |headers: HeaderMap| async move {
            let traceparent = headers["traceparent"].to_str().unwrap().to_owned();
            *captured.lock().unwrap() = (traceparent, headers.contains_key("tracestate"));
            r#"{"allow":true}"#
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(axum::serve(listener, app).into_future());
        let span = tracing::info_span!("request");
        let mut incoming = HeaderMap::new();
        let parent = "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01";
        incoming.insert("traceparent", parent.parse().unwrap());
        incoming.insert("tracestate", "vendor=free caller text".parse().unwrap());
        let context = TraceContextPropagator::new().extract(&HeaderExtractor(&incoming));
        span.set_parent(context).unwrap();
        let output = call(base_url).instrument(span).await;
        (output, seen.lock().unwrap().clone())
    }

    #[tokio::test]
    async fn an_outgoing_call_carries_the_trace_of_the_current_span() {
        let (_, (traceparent, has_tracestate)) = run(|url| async move {
            super::request(&reqwest::Client::new(), reqwest::Method::GET, url)
                .send()
                .await
                .unwrap()
        })
        .await;
        let trace_id = "4bf92f3577b34da6a3ce929d0e0e4736";
        assert!(traceparent.contains(trace_id), "trace");
        assert!(!has_tracestate, "tracestate was forwarded");
    }
}
