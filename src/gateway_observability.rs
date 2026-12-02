//! Vendor-neutral OpenTelemetry setup for this service.

use std::time::Duration;

use http::{HeaderMap, Request};
use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_http::{HeaderExtractor, HeaderInjector};
use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{Resource, trace::SdkTracerProvider};
use tracing::{Span, debug, info_span};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{EnvFilter, Layer as _, layer::SubscriberExt, util::SubscriberInitExt};

use crate::gateway_telemetry_logs::{log_bridge_filter, logger_provider};

pub use crate::gateway_telemetry_logs::TelemetryGuard;

/// Builds an inbound server span whose parent is the W3C context sent by the caller.
pub(crate) fn create_gateway_request_trace_span<B>(request: &Request<B>) -> Span {
    let span = info_span!(
        "request",
        method = %request.method(),
        uri = %request.uri(),
        version = ?request.version(),
    );
    global::get_text_map_propagator(|propagator| {
        if span
            .set_parent(propagator.extract(&HeaderExtractor(request.headers())))
            .is_err()
        {
            debug!("request span already had an OpenTelemetry parent");
        }
    });
    span
}

/// Adds the current tracing span's W3C context to downstream HTTP headers.
pub(crate) fn inject_current_trace_context_headers(headers: &mut HeaderMap) {
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&Span::current().context(), &mut HeaderInjector(headers));
    });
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
