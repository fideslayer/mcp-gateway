//! Provider lifecycle and OTLP log export for the gateway's telemetry.

use std::time::Duration;

use opentelemetry_otlp::{Protocol, WithExportConfig};
use opentelemetry_sdk::{Resource, logs::SdkLoggerProvider, trace::SdkTracerProvider};
use tracing_subscriber::EnvFilter;

/// Owns the process-wide providers and flushes pending spans and logs on drop.
pub struct TelemetryGuard {
    pub(crate) provider: Option<SdkTracerProvider>,
    pub(crate) logger: Option<SdkLoggerProvider>,
}

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        if let Some(Err(error)) = self.provider.take().map(|provider| provider.shutdown()) {
            eprintln!("OpenTelemetry shutdown failed: {error}");
        }
        if let Some(Err(error)) = self.logger.take().map(|logger| logger.shutdown()) {
            eprintln!("OpenTelemetry log shutdown failed: {error}");
        }
    }
}

/// Excludes the exporter's own HTTP and OpenTelemetry events from log export,
/// so a failing export cannot feed itself.
pub(crate) fn log_bridge_filter() -> EnvFilter {
    EnvFilter::new(
        "info,opentelemetry=off,opentelemetry_sdk=off,opentelemetry_otlp=off,reqwest=off,hyper=off,hyper_util=off,h2=off",
    )
}

/// Builds a batching OTLP log provider that shares the service resource with traces.
pub(crate) fn logger_provider(
    resource: Resource,
) -> Result<SdkLoggerProvider, Box<dyn std::error::Error>> {
    let exporter = opentelemetry_otlp::LogExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .with_timeout(Duration::from_secs(5))
        .build()?;
    Ok(SdkLoggerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build())
}
