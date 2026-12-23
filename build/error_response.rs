//! Generates the error body type from the pinned Registry contract.

use std::{fs, path::Path};

use serde_json::Value;

pub(crate) const CONTRACT: &str = "openapi/contracts/registry/openapi.json";

/// Writes `ErrorResponse`, one `String` field for each required property.
pub(crate) fn write_error_response(out_dir: &Path) -> Result<(), String> {
    let contract = fs::read_to_string(CONTRACT).map_err(|error| error.to_string())?;
    let contract: Value = serde_json::from_str(&contract).map_err(|error| error.to_string())?;
    let schema = &contract["components"]["schemas"]["ErrorResponse"];
    let required = schema["required"]
        .as_array()
        .ok_or("the contract has no required ErrorResponse fields")?;
    let mut fields = String::new();
    for name in required {
        let name = name.as_str().ok_or("a required field has no name")?;
        if schema["properties"][name]["type"] != "string" {
            return Err(format!("ErrorResponse.{name} is no longer a string"));
        }
        fields.push_str(&format!("    pub(crate) {name}: String,\n"));
    }
    let code =
        format!("#[derive(serde::Serialize)]\npub(crate) struct ErrorResponse {{\n{fields}}}\n");
    fs::write(out_dir.join("error_response.rs"), code).map_err(|error| error.to_string())
}
