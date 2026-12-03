use rmcp::ErrorData as McpError;
use serde_json::{Map, Value};

use crate::auth::AuthenticatedMcpPrincipal;

/// Resolves an authorized workspace selected in the MCP tool arguments.
///
/// The selection may arrive at the top level or inside the generated `path` or
/// `query` group; every supplied value must agree.
pub(super) fn selected_workspace_id(
    arguments: &Map<String, Value>,
    principal: &AuthenticatedMcpPrincipal,
) -> Result<String, McpError> {
    let grouped = |location: &str| {
        arguments
            .get(location)
            .and_then(Value::as_object)
            .and_then(|group| group.get("workspace_id"))
    };
    let mut candidates = [
        arguments.get("workspace_id"),
        grouped("path"),
        grouped("query"),
    ]
    .into_iter()
    .flatten()
    .filter_map(Value::as_str)
    .filter(|value| !value.is_empty());
    let Some(selected) = candidates.next() else {
        return Err(McpError::invalid_params("workspace_id is required", None));
    };
    if candidates.any(|other| other != selected) {
        return Err(McpError::invalid_params(
            "workspace selection conflict",
            None,
        ));
    }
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
