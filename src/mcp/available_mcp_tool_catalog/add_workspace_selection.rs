use rmcp::model::JsonObject;
use serde_json::{Map, Value};

/// Adds the workspace selector required to scope every derived service tool.
pub(super) fn with_workspace_selection(
    mut input_schema: JsonObject,
    requires_workspace_selection: bool,
) -> JsonObject {
    if !requires_workspace_selection {
        return input_schema;
    }
    let properties = input_schema
        .entry("properties")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .expect("generated input schema properties should be an object");
    properties.insert(
        "workspace_id".into(),
        serde_json::json!({
            "type": "string",
            "description": "Authorized FidesLayer workspace ID that scopes this operation."
        }),
    );
    let query_contains_workspace_id = properties
        .get("query")
        .and_then(Value::as_object)
        .and_then(|query| query.get("properties"))
        .and_then(Value::as_object)
        .is_some_and(|query_properties| query_properties.contains_key("workspace_id"));
    if query_contains_workspace_id {
        return input_schema;
    }
    let required = input_schema
        .entry("required")
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .expect("generated input schema required should be an array");
    required.push(Value::String("workspace_id".into()));
    input_schema
}
