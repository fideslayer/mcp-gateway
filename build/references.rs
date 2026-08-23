use serde_json::{Map, Value};

const PREFIX: &str = "#/components/schemas/";

/// Returns the reusable OpenAPI component schemas, if present.
pub fn component_schemas(document: &Value) -> Map<String, Value> {
    document
        .get("components")
        .and_then(Value::as_object)
        .and_then(|components| components.get("schemas"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Inlines `#/components/schemas/*` references so every tool schema is self-contained.
pub fn inline(value: &mut Value, schemas: &Map<String, Value>) -> Result<(), String> {
    walk(value, schemas, &mut Vec::new())
}

fn walk(
    value: &mut Value,
    schemas: &Map<String, Value>,
    stack: &mut Vec<String>,
) -> Result<(), String> {
    match value {
        Value::Object(object) => {
            let reference = object
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|reference| reference.strip_prefix(PREFIX))
                .map(str::to_owned);
            let Some(name) = reference else {
                return object
                    .values_mut()
                    .try_for_each(|child| walk(child, schemas, stack));
            };
            if stack.contains(&name) {
                return Err(format!("recursive schema reference: {name}"));
            }
            let mut resolved = schemas
                .get(&name)
                .cloned()
                .ok_or_else(|| format!("unknown schema reference: {name}"))?;
            stack.push(name);
            walk(&mut resolved, schemas, stack)?;
            stack.pop();
            object.remove("$ref");
            let siblings = std::mem::take(object);
            *object = resolved.as_object().cloned().unwrap_or_default();
            object.extend(siblings);
            Ok(())
        }
        Value::Array(items) => items
            .iter_mut()
            .try_for_each(|item| walk(item, schemas, stack)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::component_schemas;
    use serde_json::json;

    #[test]
    fn component_schemas_returns_defined_schemas() {
        let document = json!({
            "components": { "schemas": { "Workspace": { "type": "object" } } }
        });

        assert!(component_schemas(&document).contains_key("Workspace"));
    }

    #[test]
    fn component_schemas_is_empty_when_components_are_missing() {
        assert!(component_schemas(&json!({ "paths": {} })).is_empty());
    }
}
