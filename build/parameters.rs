use serde_json::{Map, Value, json};

use crate::catalog::CatalogError;

pub fn group(
    properties: &mut Map<String, Value>,
    required: &mut Vec<Value>,
    location: &str,
    parameters: Option<&Value>,
) -> Result<(), CatalogError> {
    let Some(parameters) = parameters else {
        return Ok(());
    };
    let parameters = parameters
        .as_array()
        .ok_or_else(|| CatalogError::ParametersNotArray {
            location: location.into(),
        })?;
    let mut fields = Map::new();
    let mut needed = Vec::new();
    for parameter in parameters {
        if parameter.get("in").and_then(Value::as_str) != Some(location) {
            continue;
        }
        let name = parameter
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| CatalogError::ParameterNameMissing {
                location: location.into(),
            })?;
        fields.insert(
            name.into(),
            parameter
                .get("schema")
                .cloned()
                .unwrap_or_else(|| json!({})),
        );
        if parameter.get("required").and_then(Value::as_bool) == Some(true) {
            needed.push(Value::String(name.into()));
        }
    }
    if fields.is_empty() {
        return Ok(());
    }
    let group = properties
        .entry(location)
        .or_insert_with(object_schema)
        .as_object_mut()
        .expect("generator creates object groups");
    group
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .expect("groups have properties")
        .extend(fields);
    if !needed.is_empty() {
        group
            .entry("required")
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .expect("groups have requirements")
            .extend(needed);
    }
    let location = Value::String(location.into());
    if !required.contains(&location) {
        required.push(location);
    }
    Ok(())
}

fn object_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}
