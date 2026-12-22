use std::time::Duration;

use http::StatusCode;
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Upper bound for one Auth Service call. The shared HTTP client sets no timeout of its own.
pub(crate) const AUTH_SERVICE_TIMEOUT: Duration = Duration::from_secs(10);

/// Why an Auth Service call gave no usable answer. Holds kinds and codes, never the URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuthServiceOutage {
    /// Transport failure kind from `transport_error_kind`, e.g. "timeout" or "connect".
    Transport(&'static str),
    /// Auth Service answered with an outage status (see `is_outage_status`).
    Status(u16),
    /// Auth Service answered, but the reply could not be read as expected.
    Unreadable(&'static str),
}

/// 5xx, 408 and 429 mean Auth Service could not decide. They are an outage, never a refusal.
pub(crate) fn is_outage_status(status: StatusCode) -> bool {
    status.is_server_error()
        || status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::TOO_MANY_REQUESTS
}

/// Logs the outage cause and the trace id. Call it once, where the outage is handled.
pub(crate) fn log_auth_service_outage(call: &'static str, outage: AuthServiceOutage) {
    let trace_id = tracing::Span::current()
        .context()
        .span()
        .span_context()
        .trace_id();
    let trace_code = if trace_id == TraceId::INVALID {
        "-".to_owned()
    } else {
        trace_id.to_string()
    };
    tracing::warn!(call, cause = ?outage, trace_code = %trace_code, "auth service unavailable");
}
