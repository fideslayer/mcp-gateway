//! OpenAPI schema definitions shared by multiple operations.
//!
//! An OpenAPI document stores reusable request and response models under
//! `components.schemas`. Operations refer to those models with JSON references
//! such as `#/components/schemas/WorkspaceExport`. The MCP Gateway extracts
//! this map while generating tool schemas so [`super::references::inline`]
//! can replace those references with self-contained JSON schemas.

use serde_json::{Map, Value};

/// Extracts `components.schemas` from an OpenAPI document.
///
/// A missing or malformed `components.schemas` section means that the
/// document has no reusable schemas, so this returns an empty map.
pub fn from_openapi_document(document: &Value) -> Map<String, Value> {
    document
        .get("components")
        .and_then(Value::as_object)
        .and_then(|components| components.get("schemas"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "component_schemas_tests.rs"]
mod tests;
