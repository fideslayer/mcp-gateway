use rmcp::ErrorData as McpError;
use serde_json::{Map, Value, json};

use crate::mcp::available_mcp_tool_catalog::{AvailableMcpTool, group_contains_workspace_id};

/// Pins the selected workspace into every `path`/`query` group that carries `workspace_id`,
/// so the downstream request can never target a workspace other than the signed one.
pub(super) fn pin_selected_workspace(
    tool: &AvailableMcpTool,
    arguments: &mut Map<String, Value>,
    workspace_id: &str,
) -> Result<(), McpError> {
    let schema = tool.tool();
    let Some(properties) = schema
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
    else {
        return Ok(());
    };
    for location in ["path", "query"] {
        if !group_contains_workspace_id(properties, location) {
            continue;
        }
        let group = arguments
            .entry(location)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or_else(|| {
                McpError::invalid_params(format!("{location} must be an object"), None)
            })?;
        group.insert("workspace_id".into(), Value::String(workspace_id.into()));
    }
    Ok(())
}
