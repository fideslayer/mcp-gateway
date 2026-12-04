use rmcp::model::JsonObject;
use serde_json::Value;

/// Reports whether an input-schema group already contains `workspace_id`.
///
/// OpenAPI-derived MCP schemas store path and query parameters in named groups.
/// This check prevents the Gateway from adding a duplicate top-level selector
/// when the downstream operation already receives its workspace in the path or
/// query string.
pub(crate) fn group_contains_workspace_id(properties: &JsonObject, location: &str) -> bool {
    properties
        .get(location)
        .and_then(Value::as_object)
        .and_then(|group| group.get("properties"))
        .and_then(Value::as_object)
        .is_some_and(|group_properties| group_properties.contains_key("workspace_id"))
}

#[cfg(test)]
#[path = "workspace_parameter_tests.rs"]
mod tests;
