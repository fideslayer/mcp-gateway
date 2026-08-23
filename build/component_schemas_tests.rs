use super::extract;
use serde_json::json;

#[test]
fn extracts_defined_component_schemas() {
    let document = json!({
        "components": { "schemas": { "Workspace": { "type": "object" } } }
    });

    assert!(extract(&document).contains_key("Workspace"));
}

#[test]
fn returns_empty_map_when_components_are_missing() {
    assert!(extract(&json!({ "paths": {} })).is_empty());
}
