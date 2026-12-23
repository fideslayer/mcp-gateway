use serde_json::{Map, Value};

use super::CatalogError;

const PREFIX: &str = "#/components/schemas/";

/// Inlines `#/components/schemas/*` references so every tool schema is self-contained.
pub fn inline(value: &mut Value, schemas: &Map<String, Value>) -> Result<(), CatalogError> {
    walk(value, schemas, &mut Vec::new())
}

fn walk(
    value: &mut Value,
    schemas: &Map<String, Value>,
    stack: &mut Vec<String>,
) -> Result<(), CatalogError> {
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
                return Err(CatalogError::RecursiveSchema { name });
            }
            let mut resolved = schemas
                .get(&name)
                .cloned()
                .ok_or_else(|| CatalogError::UnknownSchema { name: name.clone() })?;
            stack.push(name.clone());
            walk(&mut resolved, schemas, stack)?;
            stack.pop();
            let Value::Object(fields) = resolved else {
                return Err(CatalogError::SchemaNotObject { name });
            };
            object.remove("$ref");
            let siblings = std::mem::take(object);
            *object = fields;
            object.extend(siblings);
            Ok(())
        }
        Value::Array(items) => items
            .iter_mut()
            .try_for_each(|item| walk(item, schemas, stack)),
        _ => Ok(()),
    }
}
