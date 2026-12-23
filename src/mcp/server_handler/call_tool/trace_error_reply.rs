use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{CallToolResponse, ErrorCode},
    service::RequestContext,
};
use tracing::{error, warn};

use crate::request_trace_code::{append_trace_code_block, request_trace_code, trace_error_fields};

pub(super) fn trace_code_of(context: &RequestContext<RoleServer>) -> Option<String> {
    context
        .extensions
        .get::<Parts>()
        .and_then(|parts| request_trace_code(&parts.extensions))
}

/// Puts the trace code into each error reply of a tool call and logs every error with it.
pub(super) fn add_trace_code(
    result: Result<CallToolResponse, McpError>,
    trace_code: Option<&str>,
    tool: &str,
) -> Result<CallToolResponse, McpError> {
    let log_code = trace_code.unwrap_or("-");
    match &result {
        Err(mcp_error) if mcp_error.code == ErrorCode::INTERNAL_ERROR => error!(
            trace_code = %log_code,
            tool = %tool,
            error_code = mcp_error.code.0,
            "mcp tool call returned an error"
        ),
        Err(mcp_error) => warn!(
            trace_code = %log_code,
            tool = %tool,
            error_code = mcp_error.code.0,
            "mcp tool call returned an error"
        ),
        Ok(CallToolResponse::Complete(response)) if response.is_error == Some(true) => warn!(
            trace_code = %log_code,
            tool = %tool,
            "mcp tool call returned an error"
        ),
        Ok(_) => {}
    }
    match result {
        Err(error) => Err(match trace_code {
            Some(code) => error_with_trace_code(error, code),
            None => error,
        }),
        Ok(CallToolResponse::Complete(response)) => Ok(CallToolResponse::Complete(
            append_trace_code_block(response, trace_code),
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
mod tests {
    use rmcp::model::{CallToolResult, ContentBlock};

    use super::*;

    #[test]
    fn without_a_trace_code_replies_stay_unchanged() {
        let error = McpError::invalid_params("bad", None);
        let unchanged = add_trace_code(Err(error.clone()), None, "tool");
        assert_eq!(unchanged.unwrap_err(), error);
        let reply = CallToolResult::error(vec![ContentBlock::text("bad")]);
        match add_trace_code(Ok(CallToolResponse::Complete(reply.clone())), None, "tool") {
            Ok(CallToolResponse::Complete(kept)) => assert_eq!(kept, reply),
            _ => panic!("expected a complete reply"),
        }
    }
}
