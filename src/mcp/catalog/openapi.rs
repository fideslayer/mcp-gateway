use std::collections::BTreeMap;

use rmcp::model::JsonObject;
use serde_json::{Map, Value};

use super::{
    CatalogError, CatalogTool, ToolCatalog, catalog,
    schema::{merge_parameters, normalize_refs, request_body_schema},
    tool,
};

pub(super) fn parse(document: Value) -> Result<ToolCatalog, CatalogError> {
    let paths = document
        .get("paths")
        .and_then(Value::as_object)
        .ok_or(CatalogError::MissingPaths)?;
    let components = document
        .get("components")
        .and_then(|components| components.get("schemas"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut tools = BTreeMap::new();
    for path in paths.values().filter_map(Value::as_object) {
        for method in [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ] {
            let Some(operation) = path.get(method).and_then(Value::as_object) else {
                continue;
            };
            let Some(metadata) = operation.get("x-fideslayer-mcp") else {
                continue;
            };
            insert_tool(&mut tools, &components, path, operation, metadata)?;
        }
    }
    Ok(catalog(tools))
}

fn insert_tool(
    tools: &mut BTreeMap<String, CatalogTool>,
    components: &Map<String, Value>,
    path: &Map<String, Value>,
    operation: &Map<String, Value>,
    metadata: &Value,
) -> Result<(), CatalogError> {
    let name = metadata
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or(CatalogError::MissingName)?;
    let read_only = metadata
        .get("readOnly")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let description = description(name, metadata, operation);
    let catalog_tool = tool(
        name,
        description,
        read_only,
        input_schema(components, path, operation)?,
    );
    if tools.insert(name.to_owned(), catalog_tool).is_some() {
        return Err(CatalogError::DuplicateName(name.to_owned()));
    }
    Ok(())
}

fn description<'a>(
    name: &'a str,
    metadata: &'a Value,
    operation: &'a Map<String, Value>,
) -> &'a str {
    metadata
        .get("description")
        .and_then(Value::as_str)
        .or_else(|| operation.get("summary").and_then(Value::as_str))
        .or_else(|| operation.get("description").and_then(Value::as_str))
        .unwrap_or(name)
}

fn input_schema(
    components: &Map<String, Value>,
    path: &Map<String, Value>,
    operation: &Map<String, Value>,
) -> Result<JsonObject, CatalogError> {
    let mut schema = request_body_schema(operation)?;
    normalize_refs(&mut schema, components);
    merge_parameters(&mut schema, path.get("parameters"))?;
    merge_parameters(&mut schema, operation.get("parameters"))?;
    Ok(schema)
}
