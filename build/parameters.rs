use std::collections::HashSet;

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
        let mut seen = HashSet::new();
        for parameter in parameters {
            let parameter = input_shape::object(parameter, "parameter")?;
            if parameter.contains_key("$ref") {
                return Err(input_shape::wrong("parameter", "an object without $ref"));
            }
            if place(parameter)? != location {
                continue;
            }
            let name = parameter_name(parameter, location)?;
            if !seen.insert(name) {
                let (location, name) = (location.into(), name.into());
                return Err(CatalogError::DuplicateParameter { location, name });
            }
            fields.insert(name.into(), super::parameter_schema(parameter, name)?);
            // A later list overrides an earlier parameter of the same name, so it decides `required`.
            needed.retain(|known| *known != name);
            if is_required(parameter, name)? {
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

fn parameter_name<'a>(
    parameter: &'a Map<String, Value>,
    location: &str,
) -> Result<&'a str, CatalogError> {
    let Some(name) = parameter.get("name") else {
        return Err(CatalogError::ParameterNameMissing {
            location: location.into(),
        });
    };
    name.as_str()
        .filter(|name| !name.is_empty())
        .ok_or_else(|| input_shape::wrong("parameter.name", "a non-empty string"))
}

/// Absent means optional; the field label names the parameter.
fn is_required(parameter: &Map<String, Value>, name: &str) -> Result<bool, CatalogError> {
    let Some(flag) = parameter.get("required") else {
        return Ok(false);
    };
    let field = format!("parameter.required of {name}");
    flag.as_bool()
        .ok_or_else(|| input_shape::wrong(&field, "a boolean"))
}
