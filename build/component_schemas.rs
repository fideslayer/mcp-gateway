use serde_json::{Map, Value};

/// Extracts reusable OpenAPI component schemas for tool-schema generation.
pub fn extract(document: &Value) -> Map<String, Value> {
    document
        .get("components")
        .and_then(Value::as_object)
        .and_then(|components| components.get("schemas"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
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
}
