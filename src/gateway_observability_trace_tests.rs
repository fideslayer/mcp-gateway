use axum::{Router, http::HeaderMap};
use opentelemetry::{propagation::TextMapPropagator, trace::TracerProvider as _};
use opentelemetry_http::HeaderExtractor;
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use std::{future::IntoFuture, sync::Arc, sync::Mutex};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

const CALLER_TRACE_ID: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
const CALLER_SPAN_ID: &str = "00f067aa0ba902b7";

/// Runs `call` in a span with a caller context, against a local server that allows all.
/// Returns the output, the `traceparent` the server got, and whether it got `tracestate`.
pub(crate) async fn run<F: Future>(call: impl FnOnce(String) -> F) -> (F::Output, (String, bool)) {
    let provider = SdkTracerProvider::builder().build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
    let _guard = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
    let seen = Arc::new(Mutex::new((String::new(), false)));
    let captured = seen.clone();
    let app = Router::new().fallback(move |headers: HeaderMap| async move {
        let traceparent = headers
            .get("traceparent")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        *captured.lock().unwrap() = (traceparent, headers.contains_key("tracestate"));
        r#"{"allow":true}"#
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(axum::serve(listener, app).into_future());
    let span = tracing::info_span!("request");
    let mut incoming = HeaderMap::new();
    let parent = format!("00-{CALLER_TRACE_ID}-{CALLER_SPAN_ID}-01");
    incoming.insert("traceparent", parent.parse().unwrap());
    incoming.insert("tracestate", "vendor=free caller text".parse().unwrap());
    let context = TraceContextPropagator::new().extract(&HeaderExtractor(&incoming));
    span.set_parent(context).unwrap();
    let output = call(base_url).instrument(span).await;
    (output, seen.lock().unwrap().clone())
}

/// Checks the `traceparent` and `tracestate` that the server received from an outgoing call.
pub(crate) fn assert_callers_trace(traceparent: &str, has_tracestate: bool) {
    let fields: Vec<&str> = traceparent.split('-').collect();
    assert_eq!(fields.get(1), Some(&CALLER_TRACE_ID), "trace id not sent");
    assert_eq!(fields.len(), 4, "traceparent does not have four fields");
    assert_eq!(fields[0], "00", "traceparent version is not 00");
    let span_id = fields[2];
    assert_eq!(span_id.len(), 16, "span id is not 16 hex digits");
    assert!(
        span_id.chars().all(|c| c.is_ascii_hexdigit()),
        "span id is not hex"
    );
    assert_ne!(span_id, "0000000000000000", "span id is all zeros");
    assert_ne!(span_id, CALLER_SPAN_ID, "span id is the caller's span id");
    assert_eq!(fields[3].len(), 2, "trace flags are not 2 hex digits");
    assert!(!has_tracestate, "tracestate was forwarded");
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
    assert_callers_trace(&traceparent, has_tracestate);
}

#[test]
fn a_call_outside_a_trace_sends_no_traceparent() {
    let request = super::request(
        &reqwest::Client::new(),
        reqwest::Method::GET,
        "http://127.0.0.1/",
    )
    .build()
    .unwrap();
    assert!(
        !request.headers().contains_key("traceparent"),
        "traceparent sent outside a trace"
    );
    assert!(
        !request.headers().contains_key("tracestate"),
        "tracestate sent outside a trace"
    );
}
