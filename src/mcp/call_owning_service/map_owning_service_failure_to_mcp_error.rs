use crate::{
    gateway_request_trace::mark_request_span_failed,
    mcp::available_mcp_tool_catalog::AvailableMcpTool, trusted_http_client::transport_error_kind,
};
use http::{StatusCode, request::Parts};
use rmcp::ErrorData as McpError;
use tracing::warn;

use super::{
    create_service_identity_assertion::ServiceIdentityAssertionError,
    request_trace_code::request_trace_code, unreadable_reply::UnreadableReply,
};

pub(crate) fn signed_service_identity_headers_could_not_be_created(
    error: &ServiceIdentityAssertionError,
    parts: &Parts,
) -> McpError {
    warn!(%error, "signed service identity headers could not be created");
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

pub(crate) fn owning_service_could_not_be_reached(
    tool: &AvailableMcpTool,
    error: &reqwest::Error,
    parts: &Parts,
) -> McpError {
    let trace_code = request_trace_code(parts);
    warn!(
        reason = %transport_error_kind(error),
        tool = %tool.name,
        trace_code = trace_code.as_deref().map(tracing::field::display),
        "owning service could not be reached"
    );
    mark_request_span_failed(&parts.extensions);
    McpError::internal_error("Service unavailable", None)
}

/// Logs a reply that cannot be read. The trace code is logged only when one exists.
fn warn_unreadable(
    tool: &AvailableMcpTool,
    status: StatusCode,
    reply: &UnreadableReply,
    trace_code: Option<&str>,
) {
    warn!(
        reason = %reply.reason(),
        %status,
        tool = %tool.name,
        trace_code = trace_code.map(tracing::field::display),
        "owning service reply unreadable"
    );
}

/// Logs a non-2xx reply that cannot be read. The caller keeps the Null body.
pub(super) fn log_unreadable_error_reply(
    tool: &AvailableMcpTool,
    status: StatusCode,
    reply: &UnreadableReply,
    parts: &Parts,
) {
    let trace_code = request_trace_code(parts);
    warn_unreadable(tool, status, reply, trace_code.as_deref());
}

/// Logs a 2xx reply that is not JSON, on a status that declares no JSON. Logs no body.
pub(super) fn log_non_json_success_reply(tool: &AvailableMcpTool, status: StatusCode) {
    warn!(
        tool = %tool.name,
        %status,
        "owning service reply is not JSON, and no JSON is declared for this status"
    );
}

/// Logs and marks an unreadable 2xx reply. Returns the tool error for the caller.
pub(super) fn owning_service_reply_unreadable(
    tool: &AvailableMcpTool,
    status: StatusCode,
    reply: &UnreadableReply,
    parts: &Parts,
) -> McpError {
    let trace_code = request_trace_code(parts);
    warn_unreadable(tool, status, reply, trace_code.as_deref());
    mark_request_span_failed(&parts.extensions);
    let next_step = if tool.read_only {
        "Try again."
    } else {
        "A change can be applied already: check before you try again."
    };
    let trace = trace_code.map_or_else(String::new, |code| format!(" Trace code: {code}."));
    McpError::internal_error(
        format!(
            "The service answered, but {}. {next_step}{trace}",
            reply.cause()
        ),
        None,
    )
}
