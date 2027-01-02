use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{CallToolResponse, ErrorCode},
    service::RequestContext,
};
use tracing::{error, warn};

use crate::request_trace_code::{
    ReplyTraceCode, append_trace_code_block, request_trace_code, trace_code_or_random,
    trace_error_fields,
};

/// The request's trace code, or a random one when tracing export is off. It stays
/// on the request, so a cause log carries the same code as the reply.
pub(super) fn trace_code_of(context: &mut RequestContext<RoleServer>) -> String {
    let parts = context.extensions.get_mut::<Parts>();
    let trace_code = parts
        .as_ref()
        .and_then(|parts| request_trace_code(&parts.extensions));
    let trace_code = trace_code_or_random(trace_code);
    if let Some(parts) = parts {
        let kept = ReplyTraceCode(trace_code.clone());
        parts.extensions.insert(kept);
    }
    trace_code
}

/// Puts the trace code into each error reply of a tool call and logs every error with it.
/// `reason` is the fixed cause of the failure, or `None` when the call succeeded.
pub(super) fn add_trace_code(
    result: Result<CallToolResponse, McpError>,
    trace_code: &str,
    tool: &str,
    reason: Option<&str>,
) -> Result<CallToolResponse, McpError> {
    match &result {
        Err(mcp_error) if mcp_error.code == ErrorCode::INTERNAL_ERROR => error!(
            trace_code = %trace_code,
            tool = %tool,
            error_code = mcp_error.code.0,
            reason = reason,
            "mcp tool call returned an error"
        ),
        Err(mcp_error) => warn!(
            trace_code = %trace_code,
            tool = %tool,
            error_code = mcp_error.code.0,
            reason = reason,
            "mcp tool call returned an error"
        ),
        Ok(CallToolResponse::Complete(response)) if response.is_error == Some(true) => warn!(
            trace_code = %trace_code,
            tool = %tool,
            reason = reason,
            "mcp tool call returned an error"
        ),
        Ok(_) => {}
    }
    match result {
        Err(error) => Err(error_with_trace_code(error, trace_code)),
        Ok(CallToolResponse::Complete(response)) => Ok(CallToolResponse::Complete(
            append_trace_code_block(response, Some(trace_code)),
        )),
        ok => ok,
    }
}

fn error_with_trace_code(error: McpError, code: &str) -> McpError {
    let (message, data) = trace_error_fields(&error.message, error.data, code);
    McpError {
        message: message.into(),
        data: Some(data),
        ..error
    }
}

#[cfg(test)]
#[path = "trace_error_reply_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "trace_error_reply_data_tests.rs"]
mod data_tests;
