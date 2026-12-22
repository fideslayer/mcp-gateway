use crate::{
    gateway_request_trace::mark_request_span_failed,
    mcp::available_mcp_tool_catalog::AvailableMcpTool, trusted_http_client::transport_error_kind,
};
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::warn;

use super::map_owning_service_failure_to_mcp_error::request_trace_code;

/// Reads the JSON body. Non-2xx replies keep a Null body when unreadable.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, McpError> {
    let status = response.status();
    let reason = match response.bytes().await {
        Ok(bytes) if bytes.is_empty() => return Ok(Value::Null),
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(value) => return Ok(value),
            Err(_) => "not_json".to_owned(),
        },
        Err(error) => transport_error_kind(&error).to_string(),
    };
    if !status.is_success() {
        return Ok(Value::Null);
    }
    warn!(
        %reason,
        %status,
        tool = %tool.name,
        trace_code = %request_trace_code(parts),
        "owning service reply unreadable"
    );
    mark_request_span_failed(&parts.extensions);
    Err(McpError::internal_error(
        format!(
            "The service answered, but the reply could not be read. A change can be applied already: check before you try again. Trace code: {}.",
            request_trace_code(parts)
        ),
        None,
    ))
}
