//! Generates the error body type from the pinned Registry contract.

use std::{fs, path::Path};

use serde_json::Value;

use super::error_response_error::ErrorResponseError;

pub(crate) const CONTRACT: &str = "openapi/contracts/registry/openapi.json";

/// Writes `ErrorResponse`, one `String` field for each required property.
pub(crate) fn write_error_response(out_dir: &Path) -> Result<(), ErrorResponseError> {
    let path = || CONTRACT.into();
    let contract = fs::read_to_string(CONTRACT).map_err(|source| ErrorResponseError::Read {
        path: path(),
        source,
    })?;
    let contract: Value =
        serde_json::from_str(&contract).map_err(|source| ErrorResponseError::Parse {
            path: path(),
            source,
        })?;
    let schema = &contract["components"]["schemas"]["ErrorResponse"];
    let required = schema["required"]
        .as_array()
        .ok_or(ErrorResponseError::NoFields)?;
    let mut fields = String::new();
    for name in required.iter().filter_map(Value::as_str) {
        if schema["properties"][name]["type"] != "string" {
            return Err(ErrorResponseError::NotAString(name.to_owned()));
        }
        fields.push_str(&format!("    pub(crate) {name}: String,\n"));
    }
    let code =
        format!("#[derive(serde::Serialize)]\npub(crate) struct ErrorResponse {{\n{fields}}}\n");
    let file = out_dir.join("error_response.rs");
    fs::write(&file, code).map_err(|source| ErrorResponseError::Write { path: file, source })
}
