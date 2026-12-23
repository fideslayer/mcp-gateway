use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{CallToolResponse, ContentBlock},
    service::RequestContext,
};
use serde_json::{Map, Value};
use tracing::warn;

use crate::request_trace_code::{request_trace_code, with_trace_code};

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
    let is_error = match &result {
        Err(_) => true,
        Ok(CallToolResponse::Complete(response)) => response.is_error == Some(true),
        Ok(_) => false,
    };
    if is_error {
        warn!(
            trace_code = %trace_code.unwrap_or("-"),
            tool = %tool,
            "mcp tool call returned an error"
        );
    }
    match result {
        Err(error) => Err(match trace_code {
            Some(code) => error_with_trace_code(error, code),
            None => error,
        }),
        Ok(CallToolResponse::Complete(mut response)) if response.is_error == Some(true) => {
            if let Some(code) = trace_code {
                let text = with_trace_code("", Some(code));
                response.content.push(ContentBlock::text(text));
            }
            Ok(CallToolResponse::Complete(response))
        }
        ok => ok,
    }
}

fn error_with_trace_code(error: McpError, code: &str) -> McpError {
    let mut data = match error.data {
        Some(Value::Object(data)) => data,
        _ => Map::new(),
    };
    data.insert("trace_code".into(), code.into());
    McpError {
        message: with_trace_code(&error.message, Some(code)).into(),
        data: Some(Value::Object(data)),
        ..error
    }
}
