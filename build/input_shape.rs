//! Reads the catalog inputs and checks the shape of the parts the catalog uses.
//!
//! An absent field is fine; a field of the wrong type is an error.

use std::{fs, path::Path};

use serde::Deserialize;
use serde_json::{Map, Value};

use super::CatalogError;

/// Reads and parses one JSON input file.
pub fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, CatalogError> {
    let bytes = fs::read(path).map_err(|source| CatalogError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|source| CatalogError::ParseJson {
        path: path.to_path_buf(),
        source,
    })
}

pub fn wrong(field: &str, expected: &'static str) -> CatalogError {
    CatalogError::WrongShape {
        field: field.into(),
        expected,
    }
}

pub fn object<'a>(value: &'a Value, field: &str) -> Result<&'a Map<String, Value>, CatalogError> {
    value.as_object().ok_or_else(|| wrong(field, "an object"))
}

pub fn optional_bool(
    object: &Map<String, Value>,
    field: &str,
) -> Result<Option<bool>, CatalogError> {
    object
        .get(field)
        .map(|value| value.as_bool().ok_or_else(|| wrong(field, "a boolean")))
        .transpose()
}

pub fn optional_string<'a>(
    object: &'a Map<String, Value>,
    field: &str,
) -> Result<Option<&'a str>, CatalogError> {
    object
        .get(field)
        .map(|value| value.as_str().ok_or_else(|| wrong(field, "a string")))
        .transpose()
}

/// Returns the path item object after checking that every key is one the catalog allows.
pub fn path_item<'a>(
    route: &str,
    value: &'a Value,
) -> Result<&'a Map<String, Value>, CatalogError> {
    let item = value
        .as_object()
        .ok_or_else(|| CatalogError::PathItemNotObject { path: route.into() })?;
    match item.keys().find(|key| !allowed_path_key(key)) {
        Some(key) => Err(CatalogError::UnsupportedPathKey {
            route: route.into(),
            key: key.clone(),
        }),
        None => Ok(item),
    }
}

/// The HTTP method for a path item key, when the key is an HTTP method.
pub fn method(key: &str) -> Option<&'static str> {
    match key {
        "get" => Some("GET"),
        "put" => Some("PUT"),
        "post" => Some("POST"),
        "delete" => Some("DELETE"),
        "patch" => Some("PATCH"),
        _ => None,
    }
}

const SHARED_KEYS: [&str; 4] = ["parameters", "summary", "description", "servers"];

fn allowed_path_key(key: &str) -> bool {
    let extension = key.starts_with("x-") && !key.starts_with("x-mcp-");
    extension || method(key).is_some() || SHARED_KEYS.contains(&key)
}

/// Checks `components` and, when present, `components.schemas`.
pub fn components(document: &Value) -> Result<(), CatalogError> {
    let Some(components) = document.get("components") else {
        return Ok(());
    };
    if let Some(schemas) = object(components, "components")?.get("schemas") {
        object(schemas, "components.schemas")?;
    }
    Ok(())
}
