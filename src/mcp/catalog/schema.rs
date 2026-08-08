use rmcp::model::JsonObject;
use serde_json::{Map, Value};

use super::{CatalogError, parameters::group};

pub(super) fn input_schema(
    operation: &Map<String, Value>,
    path: &Map<String, Value>,
) -> Result<JsonObject, CatalogError> {
    let mut properties = Map::new();
    let mut required = Vec::new();
    group(
        &mut properties,
        &mut required,
        "path",
        path.get("parameters"),
    )?;
    group(
        &mut properties,
        &mut required,
        "path",
        operation.get("parameters"),
    )?;
    group(
        &mut properties,
        &mut required,
        "query",
        operation.get("parameters"),
    )?;
    if let Some(body) = body_schema(operation) {
        properties.insert("body".into(), body);
        if operation
            .get("requestBody")
            .and_then(|value| value.get("required"))
            .and_then(Value::as_bool)
            == Some(true)
        {
            required.push(Value::String("body".into()));
        }
    }
    let mut schema = Map::from_iter([
        (String::from("type"), Value::String("object".into())),
        (String::from("properties"), Value::Object(properties)),
    ]);
    if !required.is_empty() {
        schema.insert("required".into(), Value::Array(required));
    }
    Ok(schema)
}

fn body_schema(operation: &Map<String, Value>) -> Option<Value> {
    operation
        .get("requestBody")?
        .get("content")?
        .get("application/json")?
        .get("schema")
        .cloned()
}
