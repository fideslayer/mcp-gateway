use super::{
    map_owning_service_failure_to_mcp_error::{
        log_unreadable_error_reply, owning_service_reply_unreadable,
    },
    unreadable_reply::UnreadableReply,
};
use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;

/// Their OpenAPI 200 response declares no content type, so the reply is raw file bytes.
const RAW_REPLY_TOOLS: [&str; 2] = ["registry__artifact", "registry__signed_artifact"];

/// Reads the JSON body. Empty and raw replies become Null. Other unreadable
/// replies fail a 2xx call and keep a Null body for a non-2xx call.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, McpError> {
    let status = response.status();
    let reply = match response.bytes().await {
        Ok(bytes) if bytes.is_empty() => return Ok(Value::Null),
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(value) => return Ok(value),
            Err(_) => UnreadableReply::NotJson,
        },
        // The URL can carry a signed query, so it never leaves this line.
        Err(error) => UnreadableReply::Transport(error.without_url()),
    };
    if RAW_REPLY_TOOLS.contains(&tool.name.as_str()) {
        return Ok(Value::Null);
    }
    if !status.is_success() {
        log_unreadable_error_reply(tool, status, &reply, parts);
        return Ok(Value::Null);
    }
    Err(owning_service_reply_unreadable(tool, status, &reply, parts))
}
