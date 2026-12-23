use opentelemetry::trace::{TraceContextExt, TraceId};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::gateway_request_trace::GatewayRequestSpan;

impl GatewayRequestSpan {
    /// The trace id of this request, when telemetry gives it one.
    pub(crate) fn trace_code(&self) -> Option<String> {
        let trace_id = self.0.context().span().span_context().trace_id();
        (trace_id != TraceId::INVALID).then(|| trace_id.to_string())
    }
}
