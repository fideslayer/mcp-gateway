use std::time::Duration;

use http::{HeaderMap, header::RETRY_AFTER};
use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Upper bound for one Auth Service call. Shorter than the timeout of the shared HTTP client.
pub(crate) const AUTH_SERVICE_TIMEOUT: Duration = Duration::from_secs(10);

/// Why an Auth Service call gave no usable answer. Holds kinds and codes, never the URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum AuthServiceOutage {
    /// Transport failure kind from `transport_error_kind`, e.g. "timeout" or "connect".
    #[error("auth service call failed in transport: {0}")]
    Transport(&'static str),
    /// Auth Service answered with a status its contract does not give for a decision or a refusal.
    #[error("auth service answered with unexpected status {0}")]
    Status(u16),
    /// Auth Service answered, but the reply could not be read as expected.
    #[error("auth service reply could not be read: {0}")]
    Unreadable(&'static str),
}

impl AuthServiceOutage {
    /// The `reason` and `status` log fields. Only a 200 reply is ever read as a body.
    fn reason_and_status(self) -> (Option<&'static str>, Option<u16>) {
        match self {
            Self::Transport(kind) => (Some(kind), None),
            Self::Status(status) => (None, Some(status)),
            Self::Unreadable(kind) => (Some(kind), Some(200)),
        }
    }
}

/// Sent to the client when Auth Service gave no usable Retry-After.
pub(crate) const DEFAULT_RETRY_AFTER_SECS: u64 = 5;

/// Longest wait passed on from Auth Service: a longer one would lock a client out after recovery.
const MAX_RETRY_AFTER_SECS: u64 = 60;

/// Auth Service's Retry-After when it is whole seconds from 1 to the limit, else the default.
pub(crate) fn retry_after_secs(headers: &HeaderMap) -> u64 {
    headers
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .filter(|secs| (1..=MAX_RETRY_AFTER_SECS).contains(secs))
        .unwrap_or(DEFAULT_RETRY_AFTER_SECS)
}

/// The trace id of `span`, or `None` when it has none.
pub(crate) fn trace_code(span: &Span) -> Option<String> {
    let trace_id = span.context().span().span_context().trace_id();
    (trace_id != TraceId::INVALID).then(|| trace_id.to_string())
}

/// Logs the outage cause and the trace id. Call it once, where the outage is handled.
pub(crate) fn log_auth_service_outage(call: &'static str, outage: AuthServiceOutage, span: &Span) {
    let trace_code = trace_code(span).map(tracing::field::display);
    let (reason, status) = outage.reason_and_status();
    tracing::error!(call, cause = ?outage, reason, status, trace_code, "auth service unavailable");
}
