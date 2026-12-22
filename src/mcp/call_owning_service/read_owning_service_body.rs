use super::{
    map_owning_service_failure_to_mcp_error::{
        log_non_json_success_reply, log_unreadable_error_reply, owning_service_reply_unreadable,
    },
    unreadable_reply::UnreadableReply,
};
use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;

/// Reads the JSON body, decided per status. An empty or non-JSON 2xx reply is an
/// error only when the contract declares JSON for that status. Otherwise it
/// becomes Null, and a non-JSON one is logged. A non-2xx reply keeps a Null body.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, McpError> {
    let status = response.status();
    let declares_json = tool.json_statuses.contains(&status.as_u16());
    let reply = match response.bytes().await {
        Ok(bytes) if bytes.is_empty() => {
            if !(status.is_success() && declares_json) {
                return Ok(Value::Null);
            }
            UnreadableReply::Empty
        }
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(value) => return Ok(value),
            Err(_) => UnreadableReply::NotJson,
        },
        // The URL can carry a signed query, so it never leaves this line.
        Err(error) => UnreadableReply::Transport(error.without_url()),
    };
    if !status.is_success() {
        log_unreadable_error_reply(tool, status, &reply, parts);
        return Ok(Value::Null);
    }
    if !declares_json && matches!(reply, UnreadableReply::NotJson) {
        log_non_json_success_reply(tool, status);
        return Ok(Value::Null);
    }
    Err(owning_service_reply_unreadable(tool, status, &reply, parts))
}
