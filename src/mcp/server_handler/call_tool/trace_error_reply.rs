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
    if let Some(reason) = error_reason(&result) {
        warn!(
            trace_code = %trace_code.unwrap_or("-"),
            tool = %tool,
            reason = ?reason,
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

/// The error text for the log, cut at its first ':'; the rest can be text of the owning service.
fn error_reason(result: &Result<CallToolResponse, McpError>) -> Option<String> {
    let text = match result {
        Err(error) => error.message.to_string(),
        Ok(CallToolResponse::Complete(response)) if response.is_error == Some(true) => response
            .content
            .iter()
            .find_map(|block| block.as_text())
            .map(|text| text.text.clone())
            .unwrap_or_default(),
        Ok(_) => return None,
    };
    Some(text.split(':').next().unwrap_or_default().to_string())
}

fn error_with_trace_code(error: McpError, code: &str) -> McpError {
    let mut data = match error.data {
        Some(Value::Object(data)) => data,
        // A non-object McpError data does not exist on this path.
        _ => Map::new(),
    };
    data.insert("trace_code".into(), code.into());
    McpError {
        message: with_trace_code(&error.message, Some(code)).into(),
        data: Some(Value::Object(data)),
        ..error
    }
}

#[cfg(test)]
mod tests {
    use rmcp::model::CallToolResult;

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
