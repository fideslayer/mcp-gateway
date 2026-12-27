use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use http::request::Parts;
use serde_json::Value;

use super::{
    dropped_discovery_token_log::log_dropped_discovery_token,
    map_owning_service_failure_to_tool_error::owning_service_could_not_be_reached,
    tool_error::ToolError,
    unreadable_reply::{
        UnreadableReply, log_non_json_success_reply, log_unreadable_error_reply,
        owning_service_reply_unreadable,
    },
};

/// Reads the JSON body, decided per status. An empty or non-JSON 2xx reply is an
/// error only when the contract declares JSON for that status. Otherwise it
/// becomes Null, and a non-JSON one is logged. A non-2xx reply keeps a Null body.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, ToolError> {
    let status = response.status();
    if status.is_success() && tool.name == "registry__list_flows" {
        log_dropped_discovery_token(&tool.name, response.headers(), parts);
    }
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
        // A body that runs out of time on a success is an error, never an empty success.
        // The URL can carry a signed query, so it never leaves this line.
        Err(error) if status.is_success() && error.is_timeout() => {
            return Err(owning_service_could_not_be_reached(
                tool,
                &error.without_url(),
                parts,
            ));
        }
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
