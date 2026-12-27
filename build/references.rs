use serde_json::{Map, Value};

use super::{CatalogError, input_shape};

const PREFIX: &str = "#/components/schemas/";
const ANNOTATIONS: [&str; 6] = [
    "description",
    "title",
    "default",
    "example",
    "examples",
    "deprecated",
];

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
            let expected = "a string starting with `#/components/schemas/`";
            // An object or boolean `$ref` is a property name, so it is walked like any key.
            let reference = match object.get("$ref") {
                None | Some(Value::Object(_) | Value::Bool(_)) => None,
                Some(Value::String(reference)) => Some(reference.clone()),
                Some(_) => return Err(input_shape::wrong("$ref", expected)),
            };
            let Some(reference) = reference else {
                return object
                    .values_mut()
                    .try_for_each(|child| walk(child, schemas, stack));
            };
            let name = reference
                .strip_prefix(PREFIX)
                .ok_or_else(|| input_shape::wrong("$ref", expected))?
                .to_owned();
            if stack.contains(&name) {
                return Err(CatalogError::RecursiveSchema { name });
            }
            let target = schemas
                .get(&name)
                .ok_or_else(|| CatalogError::UnknownSchema { name: name.clone() })?;
            let field = format!("components.schemas.{name}");
            let mut resolved = Value::Object(input_shape::object(target, &field)?.clone());
            stack.push(name);
            walk(&mut resolved, schemas, stack)?;
            stack.pop();
            object.shift_remove("$ref");
            let mut siblings = std::mem::take(object);
            siblings
                .values_mut()
                .try_for_each(|child| walk(child, schemas, stack))?;
            if let Value::Object(resolved) = resolved {
                for key in siblings.keys() {
                    if resolved.contains_key(key) && !ANNOTATIONS.contains(&key.as_str()) {
                        let expected = "absent or an annotation beside $ref";
                        return Err(input_shape::wrong(key, expected));
                    }
                }
                object.extend(resolved);
            }
            object.extend(siblings);
            Ok(())
        }
        Value::Array(items) => items
            .iter_mut()
            .try_for_each(|item| walk(item, schemas, stack)),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "references_tests.rs"]
mod tests;
