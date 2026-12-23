#[path = "parameters.rs"]
mod parameters;

use serde_json::{Map, Value};

use super::{CatalogError, references};

pub fn input(
    path: &Map<String, Value>,
    operation: &Map<String, Value>,
    schemas: &Map<String, Value>,
) -> Result<Value, CatalogError> {
    let mut properties = Map::new();
    let mut required = Vec::new();
    parameters::group(
        &mut properties,
        &mut required,
        "path",
        path.get("parameters"),
    )?;
    parameters::group(
        &mut properties,
        &mut required,
        "path",
        operation.get("parameters"),
    )?;
    parameters::group(
        &mut properties,
        &mut required,
        "query",
        operation.get("parameters"),
    )?;
    if let Some(body) = body(operation) {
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
    let mut output = Map::from_iter([
        ("type".into(), Value::String("object".into())),
        ("properties".into(), Value::Object(properties)),
    ]);
    if !required.is_empty() {
        output.insert("required".into(), Value::Array(required));
    }
    let mut output = Value::Object(output);
    references::inline(&mut output, schemas)?;
    Ok(output)
}

fn body(operation: &Map<String, Value>) -> Option<Value> {
    operation
        .get("requestBody")?
        .get("content")?
        .get("application/json")?
        .get("schema")
        .cloned()
}
