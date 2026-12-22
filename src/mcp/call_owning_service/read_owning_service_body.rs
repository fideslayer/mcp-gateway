use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use http::request::Parts;
use rmcp::ErrorData as McpError;
use serde_json::Value;

use super::map_owning_service_failure_to_mcp_error::owning_service_could_not_be_reached;

/// Reads the JSON body; a body that is not JSON becomes Null. A successful reply whose
/// body runs out of time is an error, never an empty success.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, McpError> {
    let succeeded = response.status().is_success();
    match response.json::<Value>().await {
        Err(error) if succeeded && error.is_timeout() => Err(owning_service_could_not_be_reached(
            tool,
            &error.without_url(),
            parts,
        )),
        body => Ok(body.unwrap_or(Value::Null)),
    }
}
