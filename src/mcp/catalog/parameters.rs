use rmcp::model::JsonObject;
use serde_json::{Map, Value, json};

use super::CatalogError;

pub(super) fn group(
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
        .ok_or(CatalogError::InvalidSchema("parameters must be an array"))?;
    let mut fields = Map::new();
    let mut needed = Vec::new();
    for parameter in parameters {
        if parameter.get("in").and_then(Value::as_str) != Some(location) {
            continue;
        }
        let name = parameter
            .get("name")
            .and_then(Value::as_str)
            .ok_or(CatalogError::InvalidSchema("parameter name is required"))?;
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
    insert_group(properties, required, location, fields, needed);
    Ok(())
}

fn insert_group(
    properties: &mut Map<String, Value>,
    required: &mut Vec<Value>,
    location: &str,
    fields: Map<String, Value>,
    needed: Vec<Value>,
) {
    if fields.is_empty() {
        return;
    }
    let group = properties
        .entry(location)
        .or_insert_with(|| Value::Object(object_schema()));
    let group = group
        .as_object_mut()
        .expect("catalog creates object groups");
    group
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .expect("catalog groups include properties")
        .extend(fields);
    if !needed.is_empty() {
        group
            .entry("required")
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .expect("catalog groups have array requirements")
            .extend(needed);
    }
    let location = Value::String(location.into());
    if !required.contains(&location) {
        required.push(location);
    }
}

fn object_schema() -> JsonObject {
    Map::from_iter([
        (String::from("type"), Value::String("object".into())),
        (String::from("properties"), Value::Object(Map::new())),
    ])
}
