use serde_json::{Map, Value};

use super::{CatalogError, input_shape};

/// Adds the `location` parameters of every list to `properties`, and to `required` when one is required.
pub fn group(
    properties: &mut Map<String, Value>,
    required: &mut Vec<Value>,
    location: &str,
    lists: &[Option<&Value>],
) -> Result<(), CatalogError> {
    let mut fields = Map::new();
    let mut needed: Vec<&str> = Vec::new();
    for list in lists.iter().flatten() {
        let parameters = list
            .as_array()
            .ok_or_else(|| input_shape::wrong("parameters", "an array"))?;
        for parameter in parameters {
            let parameter = input_shape::object(parameter, "parameter")?;
            if parameter.contains_key("$ref") {
                return Err(input_shape::wrong("parameter", "an object without $ref"));
            }
            if place(parameter)? != location {
                continue;
            }
            let name = parameter
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| CatalogError::ParameterNameMissing {
                    location: location.into(),
                })?;
            fields.insert(name.into(), schema(parameter)?);
            let is_required = input_shape::optional_bool(parameter, "required")?;
            if is_required == Some(true) && !needed.contains(&name) {
                needed.push(name);
            }
        }
    }
    if fields.is_empty() {
        return Ok(());
    }
    let mut group = Map::from_iter([
        ("type".into(), Value::String("object".into())),
        ("properties".into(), Value::Object(fields)),
    ]);
    if !needed.is_empty() {
        let names = needed.into_iter().map(|name| Value::String(name.into()));
        group.insert("required".into(), Value::Array(names.collect()));
    }
    properties.insert(location.into(), Value::Object(group));
    let location = Value::String(location.into());
    if !required.contains(&location) {
        required.push(location);
    }
    Ok(())
}

/// The `in` of a parameter; only `path` and `query` are supported.
fn place(parameter: &Map<String, Value>) -> Result<&str, CatalogError> {
    match parameter.get("in").and_then(Value::as_str) {
        Some(place @ ("path" | "query")) => Ok(place),
        _ => Err(input_shape::wrong("parameter.in", "`path` or `query`")),
    }
}

/// The parameter's schema, with its description copied in when the schema has none.
fn schema(parameter: &Map<String, Value>) -> Result<Value, CatalogError> {
    let schema = parameter.get("schema").ok_or(CatalogError::MissingField {
        field: "parameter.schema",
    })?;
    let mut schema = input_shape::object(schema, "parameter.schema")?.clone();
    if let Some(description) = input_shape::optional_string(parameter, "description")? {
        let text = Value::String(description.into());
        schema.entry("description").or_insert(text);
    }
    Ok(Value::Object(schema))
}
