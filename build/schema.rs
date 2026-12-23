#[path = "parameters.rs"]
mod parameters;

use serde_json::{Map, Value};

use super::{CatalogError, input_shape, references};

pub fn input(
    path: &Map<String, Value>,
    operation: &Map<String, Value>,
    schemas: &Map<String, Value>,
) -> Result<Value, CatalogError> {
    let mut properties = Map::new();
    let mut required = Vec::new();
    let lists = [path.get("parameters"), operation.get("parameters")];
    parameters::group(&mut properties, &mut required, "path", &lists)?;
    parameters::group(&mut properties, &mut required, "query", &lists)?;
    if let Some((body, needed)) = body(operation)? {
        properties.insert("body".into(), body);
        if needed {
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

/// The JSON request body schema, and whether the body is required, when there is a body.
fn body(operation: &Map<String, Value>) -> Result<Option<(Value, bool)>, CatalogError> {
    let Some(request) = operation.get("requestBody") else {
        return Ok(None);
    };
    let request = input_shape::object(request, "requestBody")?;
    if request.contains_key("$ref") {
        let expected = "an object without $ref";
        return Err(input_shape::wrong("requestBody", expected));
    }
    let needed = match request.get("required") {
        None => false,
        Some(flag) => flag
            .as_bool()
            .ok_or_else(|| input_shape::wrong("requestBody.required", "a boolean"))?,
    };
    let schema = json_schema(request)?;
    let schema = input_shape::object(schema, "requestBody.content.application/json.schema")?;
    Ok(Some((Value::Object(schema.clone()), needed)))
}

/// The parameter's schema, with its description copied in when the schema has none.
fn parameter_schema(parameter: &Map<String, Value>, name: &str) -> Result<Value, CatalogError> {
    let schema = parameter.get("schema").ok_or(CatalogError::MissingField {
        field: "parameter.schema",
    })?;
    let mut schema = input_shape::object(schema, "parameter.schema")?.clone();
    if let Some(description) = parameter.get("description") {
        let field = format!("parameter.description of {name}");
        let text = description
            .as_str()
            .ok_or_else(|| input_shape::wrong(&field, "a string"))?;
        schema
            .entry("description")
            .or_insert(Value::String(text.into()));
    }
    Ok(Value::Object(schema))
}

fn json_schema(request: &Map<String, Value>) -> Result<&Value, CatalogError> {
    let missing = |field| CatalogError::MissingField { field };
    let content = request
        .get("content")
        .ok_or(missing("requestBody.content"))?;
    let content = input_shape::object(content, "requestBody.content")?;
    let media = "requestBody.content.application/json";
    let json = content.get("application/json").ok_or(missing(media))?;
    let json = input_shape::object(json, media)?;
    json.get("schema")
        .ok_or(missing("requestBody.content.application/json.schema"))
}
