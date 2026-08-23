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
#[path = "component_schemas_tests.rs"]
mod tests;
