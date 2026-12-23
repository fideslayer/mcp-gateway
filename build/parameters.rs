use serde_json::{Map, Value, json};

use super::CatalogError;

pub fn group(
    properties: &mut Map<String, Value>,
    required: &mut Vec<Value>,
    location: &str,
    lists: &[Option<&Value>],
) -> Result<(), CatalogError> {
    let mut fields = Map::new();
    let mut needed = Vec::new();
    for parameters in lists.iter().flatten() {
        let parameters = parameters
            .as_array()
            .ok_or(CatalogError::ParametersNotArray)?;
        for parameter in parameters {
            if let Some(reference) = parameter.get("$ref") {
                return Err(CatalogError::ParameterRef {
                    reference: reference.to_string(),
                });
            }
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
    }
    if fields.is_empty() {
        return Ok(());
    }
    let mut group = Map::from_iter([
        ("type".into(), Value::String("object".into())),
        ("properties".into(), Value::Object(fields)),
    ]);
    if !needed.is_empty() {
        group.insert("required".into(), Value::Array(needed));
    }
    properties.insert(location.into(), Value::Object(group));
    let location = Value::String(location.into());
    if !required.contains(&location) {
        required.push(location);
    }
    Ok(())
}
