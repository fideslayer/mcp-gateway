use crate::{
    gateway_request_trace::{GatewayRequestSpan, mark_request_span_failed},
    trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::{Level, error, event};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use super::create_service_identity_assertion::ServiceIdentityAssertionError;
use super::rejected_request_message::{
    downstream_error_summary, is_caller_fault, rejected_request_message,
};
use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};
/// Logs a rejected call at a literal level; tracing needs the level constant.
macro_rules! log_rejection {
    ($level:path, $status:expr, $tool:expr, $body:expr, $trace:expr) => {
        event!(
            $level,
            status = %$status,
            tool = %$tool.name,
            trace_code = %$trace,
            downstream_error = ?downstream_error_summary($body),
            "owning service rejected request"
        )
    };
}

/// The request's trace id for the logs, or "-" when there is none.
fn request_trace_code(parts: &Parts) -> String {
    parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map_or_else(|| "-".into(), |id| id.to_string())
}

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> McpError {
    error!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    error!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = %request_trace_code(parts),
        "owning service could not be reached"
    );
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_rejected_request(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
    body: &Value,
    parts: &Parts,
) -> rmcp::model::CallToolResult {
    if is_caller_fault(status) {
        log_rejection!(Level::WARN, status, tool, body, request_trace_code(parts));
    } else {
        mark_request_span_failed(&parts.extensions);
        log_rejection!(Level::ERROR, status, tool, body, request_trace_code(parts));
    }
    create_failed_mcp_tool_call_result(rejected_request_message(status, body))
}

#[cfg(test)]
#[path = "fault_log_level_tests.rs"]
mod fault_log_level_tests;
#[cfg(test)]
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
