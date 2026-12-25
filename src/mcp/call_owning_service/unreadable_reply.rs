use http::request::Parts;
use tracing::warn;

use super::tool_error::ToolError;
use crate::{
    gateway_request_trace::mark_request_span_failed,
    mcp::available_mcp_tool_catalog::AvailableMcpTool, request_trace_code::request_trace_code,
};

use crate::trusted_http_client::transport_error_kind;

/// Why a reply body could not be read as JSON.
pub(super) enum UnreadableReply {
    /// A 2xx reply with no body, on a status that declares JSON.
    Empty,
    NotJson,
    /// The body read failed. The error has no URL.
    Transport(reqwest::Error),
}

impl UnreadableReply {
    pub(super) fn reason(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::NotJson => "not_json",
            Self::Transport(error) => transport_error_kind(error),
        }
    }

    pub(super) fn cause(&self) -> &'static str {
        match self {
            Self::Empty => "the reply body is empty",
            Self::NotJson => "the reply is not valid JSON",
            Self::Transport(_) => "the reply was cut off",
        }
    }
}

/// Logs a reply that cannot be read. The trace code is logged only when one exists.
fn warn_unreadable(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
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
    status: reqwest::StatusCode,
    reply: &UnreadableReply,
    parts: &Parts,
) {
    let trace_code = request_trace_code(&parts.extensions);
    warn_unreadable(tool, status, reply, trace_code.as_deref());
}

/// Logs a 2xx reply that is not JSON, on a status that declares no JSON. Logs no body.
pub(super) fn log_non_json_success_reply(tool: &AvailableMcpTool, status: reqwest::StatusCode) {
    warn!(
        tool = %tool.name,
        %status,
        "owning service reply is not JSON, and no JSON is declared for this status"
    );
}

/// Logs and marks an unreadable 2xx reply. The trace code is added by the caller of the tool.
pub(super) fn owning_service_reply_unreadable(
    tool: &AvailableMcpTool,
    status: reqwest::StatusCode,
    reply: &UnreadableReply,
    parts: &Parts,
) -> ToolError {
    let trace_code = request_trace_code(&parts.extensions);
    warn_unreadable(tool, status, reply, trace_code.as_deref());
    mark_request_span_failed(&parts.extensions);
    let next_step = if tool.read_only {
        "Try again."
    } else {
        "A change can be applied already: check before you try again."
    };
    ToolError::ServiceReplyUnreadable(format!(
        "The service answered, but {}. {next_step}",
        reply.cause()
    ))
}
