use super::group_contains_workspace_id;
use rmcp::model::JsonObject;
use serde_json::json;

#[test]
fn detects_workspace_id_in_the_requested_schema_group() {
    let properties: JsonObject = serde_json::from_value(json!({
        "path": { "properties": { "workspace_id": { "type": "string" } } }
    }))
    .expect("test properties should be an object");

    assert!(group_contains_workspace_id(&properties, "path"));
}

#[test]
fn ignores_other_schema_groups() {
    let properties: JsonObject = serde_json::from_value(json!({
        "path": { "properties": { "system_id": { "type": "string" } } },
        "query": { "properties": { "workspace_id": { "type": "string" } } }
    }))
    .expect("test properties should be an object");

    assert!(!group_contains_workspace_id(&properties, "path"));
}
