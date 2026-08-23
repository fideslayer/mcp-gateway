use super::from_openapi_document;
use serde_json::json;

#[test]
fn extracts_defined_component_schemas() {
    let document = json!({
        "components": { "schemas": { "Workspace": { "type": "object" } } }
    });

    assert!(from_openapi_document(&document).contains_key("Workspace"));
}

#[test]
fn returns_empty_map_when_components_are_missing() {
    assert!(from_openapi_document(&json!({ "paths": {} })).is_empty());
}
