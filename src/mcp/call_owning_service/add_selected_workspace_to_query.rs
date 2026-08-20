use rmcp::ErrorData as McpError;
use serde_json::{Map, Value, json};

use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

pub(super) fn add_selected_workspace_to_query(
    tool: &AvailableMcpTool,
    arguments: &mut Map<String, Value>,
    workspace_id: &str,
) -> Result<(), McpError> {
    let accepts_workspace_query = tool
        .tool()
        .input_schema
        .get("properties")
        .and_then(Value::as_object)
        .and_then(|properties| properties.get("query"))
        .and_then(Value::as_object)
        .and_then(|query| query.get("properties"))
        .and_then(Value::as_object)
        .is_some_and(|properties| properties.contains_key("workspace_id"));
    if !accepts_workspace_query {
        return Ok(());
    }
    let query = arguments
        .entry("query")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| McpError::invalid_params("query must be an object", None))?;
    query.insert("workspace_id".into(), Value::String(workspace_id.into()));
    Ok(())
}
