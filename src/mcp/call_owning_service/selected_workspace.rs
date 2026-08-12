use rmcp::ErrorData as McpError;
use serde_json::{Map, Value};

use crate::auth::AuthenticatedMcpPrincipal;

/// Resolves an authorized workspace selected in the MCP tool arguments.
pub(super) fn selected_workspace_id(
    arguments: &Map<String, Value>,
    principal: &AuthenticatedMcpPrincipal,
) -> Result<String, McpError> {
    let selected = arguments
        .get("workspace_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| McpError::invalid_params("workspace_id is required", None))?;
    if !principal.workspace_ids.iter().any(|id| id == selected) {
        return Err(McpError::invalid_params("workspace access denied", None));
    }
    if principal
        .workspace_id
        .as_deref()
        .is_some_and(|id| id != selected)
    {
        return Err(McpError::invalid_params(
            "workspace selection conflict",
            None,
        ));
    }
    Ok(selected.into())
}
