use rmcp::ErrorData as McpError;
use serde_json::{Map, Value};

use crate::auth::AuthenticatedMcpPrincipal;

/// Resolves an authorized workspace selected in the MCP tool arguments.
pub(super) fn selected_workspace_id(
    arguments: &Map<String, Value>,
    principal: &AuthenticatedMcpPrincipal,
) -> Result<String, McpError> {
    let top_level = arguments
        .get("workspace_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let query = arguments
        .get("query")
        .and_then(Value::as_object)
        .and_then(|query| query.get("workspace_id"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let selected = match (top_level, query) {
        (Some(top_level), Some(query)) if top_level != query => {
            return Err(McpError::invalid_params(
                "workspace selection conflict",
                None,
            ));
        }
        (Some(selected), _) | (_, Some(selected)) => selected,
        (None, None) => {
            return Err(McpError::invalid_params("workspace_id is required", None));
        }
    };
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
