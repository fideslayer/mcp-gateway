use rmcp::model::JsonObject;
use serde_json::{Map, Value, json};

use super::CatalogError;

pub(super) fn request_body_schema(
    operation: &Map<String, Value>,
) -> Result<JsonObject, CatalogError> {
    let body = operation
        .get("requestBody")
        .and_then(|body| body.get("content"))
        .and_then(|content| content.get("application/json"))
        .and_then(|json| json.get("schema"))
        .cloned()
        .unwrap_or_else(|| json!({ "type": "object" }));
    body.as_object().cloned().map_or_else(
        || {
            let mut schema = Map::new();
            schema.insert("type".into(), Value::String("object".into()));
            schema.insert("properties".into(), json!({ "body": body }));
            Ok(schema)
        },
        Ok,
    )
}

pub(super) fn merge_parameters(
    schema: &mut JsonObject,
    parameters: Option<&Value>,
) -> Result<(), CatalogError> {
    let Some(parameters) = parameters else {
        return Ok(());
    };
    let parameters = parameters
        .as_array()
        .ok_or(CatalogError::InvalidSchema("parameters must be an array"))?;
    for parameter in parameters {
        merge_parameter(schema, parameter)?;
    }
    Ok(())
}

fn merge_parameter(schema: &mut JsonObject, parameter: &Value) -> Result<(), CatalogError> {
    let name = parameter
        .get("name")
        .and_then(Value::as_str)
        .ok_or(CatalogError::InvalidSchema("parameter name is required"))?;
    let parameter_schema = parameter
        .get("schema")
        .ok_or(CatalogError::InvalidSchema("parameter schema is required"))?;
    let properties = schema
        .entry("properties")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or(CatalogError::InvalidSchema("properties must be an object"))?;
    properties.insert(name.to_owned(), parameter_schema.clone());
    if parameter.get("required").and_then(Value::as_bool) == Some(true) {
        required(schema)?.push(Value::String(name.to_owned()));
    }
    Ok(())
}

fn required(schema: &mut JsonObject) -> Result<&mut Vec<Value>, CatalogError> {
    let required = schema
        .entry("required")
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or(CatalogError::InvalidSchema("required must be an array"))?;
    Ok(required)
}

pub(super) fn normalize_refs(schema: &mut JsonObject, components: &Map<String, Value>) {
    if components.is_empty() {
        return;
    }
    schema.insert("$defs".into(), Value::Object(components.clone()));
    rewrite_refs_in_object(schema);
}

fn rewrite_refs(value: &mut Value) {
    match value {
        Value::Object(object) => rewrite_refs_in_object(object),
        Value::Array(values) => values.iter_mut().for_each(rewrite_refs),
        _ => {}
    }
}

fn rewrite_refs_in_object(object: &mut Map<String, Value>) {
    if let Some(Value::String(reference)) = object.get_mut("$ref") {
        *reference = reference.replacen("#/components/schemas/", "#/$defs/", 1);
    }
    object.values_mut().for_each(rewrite_refs);
}
