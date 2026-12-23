//! Vendor-neutral OpenTelemetry setup for this service.

use std::time::Duration;

use http::HeaderMap;
use opentelemetry::{global, propagation::TextMapPropagator, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_http::HeaderInjector;
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{Resource, propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{EnvFilter, Layer as _, layer::SubscriberExt, util::SubscriberInitExt};

use crate::gateway_telemetry_logs::{log_bridge_filter, logger_provider};

pub use crate::gateway_telemetry_logs::TelemetryGuard;

/// The one way to start an outgoing call: it continues the trace of the current span.
/// Only `traceparent` leaves the gateway, because `tracestate` is free text from the caller.
pub(crate) fn request(
    client: &reqwest::Client,
    method: reqwest::Method,
    url: impl reqwest::IntoUrl,
) -> reqwest::RequestBuilder {
    let propagator = TraceContextPropagator::new();
    let mut injected = HeaderMap::new();
    propagator.inject_context(
        &Span::current().context(),
        &mut HeaderInjector(&mut injected),
    );
    let mut builder = client.request(method, url);
    if let Some(traceparent) = injected.get("traceparent") {
        builder = builder.header("traceparent", traceparent);
    }
    builder
}

/// Initializes structured logs and optional OTLP trace and log export; OTLP is enabled only by
/// standard endpoint variables, so this service is independent of collector vendors.
pub fn initialize_gateway_observability(
    service_name: &'static str,
) -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let fmt_layer = tracing_subscriber::fmt::layer().with_target(false);
    global::set_text_map_propagator(opentelemetry_sdk::propagation::TraceContextPropagator::new());

    if otlp_enabled() {
        let resource = Resource::builder().with_service_name(service_name).build();
        let exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(Protocol::HttpBinary)
            .with_timeout(Duration::from_secs(5))
            .build()?;
        let logger = logger_provider(resource.clone())?;
        let provider = SdkTracerProvider::builder()
            .with_resource(resource)
            .with_batch_exporter(exporter)
            .build();
        let tracer = provider.tracer(service_name);
        global::set_tracer_provider(provider.clone());
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .with(tracing_opentelemetry::layer().with_tracer(tracer))
            .with(OpenTelemetryTracingBridge::new(&logger).with_filter(log_bridge_filter()))
            .try_init()?;
        Ok(TelemetryGuard {
            provider: Some(provider),
            logger: Some(logger),
        })
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt_layer)
            .try_init()?;
        Ok(TelemetryGuard {
            provider: None,
            logger: None,
        })
    }
}

fn otlp_enabled() -> bool {
    [
        "OTEL_EXPORTER_OTLP_ENDPOINT",
        "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
    ]
    .iter()
    .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()))
}

#[cfg(test)]
#[path = "gateway_observability_trace_tests.rs"]
pub(crate) mod trace_tests;
