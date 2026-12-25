use http::Extensions;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_subscriber::layer::SubscriberExt;

use crate::{gateway_request_trace::GatewayRequestSpan, request_trace_code::request_trace_code};

/// Runs `check` with an OpenTelemetry layer, so spans created inside it get a trace id.
fn with_otel_layer(check: impl FnOnce()) {
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    tracing::subscriber::with_default(subscriber, check);
}

#[test]
fn returns_the_request_trace_code_as_32_hex_digits() {
    with_otel_layer(|| {
        let mut extensions = Extensions::new();
        extensions.insert(GatewayRequestSpan(tracing::info_span!("request")));
        let id = request_trace_code(&extensions).expect("traced request has an id");
        assert_eq!(id.len(), 32, "{id}");
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()), "{id}");
    });
}

#[test]
fn returns_none_without_a_request_span() {
    assert_eq!(request_trace_code(&Extensions::new()), None);
}

#[test]
fn returns_none_when_the_span_has_no_trace_id() {
    let mut extensions = Extensions::new();
    extensions.insert(GatewayRequestSpan(tracing::info_span!("request")));
    assert_eq!(request_trace_code(&extensions), None);
}
