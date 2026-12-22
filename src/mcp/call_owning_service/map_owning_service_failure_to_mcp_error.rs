use crate::{
    gateway_request_trace::{GatewayRequestSpan, mark_request_span_failed},
    trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::warn;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use super::rejected_request_message::{downstream_error_summary, rejected_request_message};

use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
};

use super::create_service_identity_assertion::ServiceIdentityAssertionError;

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> McpError {
    warn!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

/// The request trace id, or `None` when no trace span exists.
fn trace_code_of(parts: &Parts) -> Option<String> {
    let span = parts.extensions.get::<GatewayRequestSpan>()?;
    let id = span.0.context().span().span_context().trace_id();
    (id != TraceId::INVALID).then(|| id.to_string())
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    warn!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = %trace_code_of(parts).as_deref().unwrap_or("-"),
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
    let code = trace_code_of(parts);
    if status.is_server_error() {
        mark_request_span_failed(&parts.extensions);
    }
    warn!(
        %status,
        tool = %tool.name,
        trace_code = code.as_deref(),
        downstream_error = ?downstream_error_summary(body),
        "owning service rejected request"
    );
    create_failed_mcp_tool_call_result(rejected_request_message(
        status,
        body,
        code.as_deref(),
        tool.read_only,
    ))
}

#[cfg(test)]
#[path = "transport_error_log_tests.rs"]
mod transport_error_log_tests;
