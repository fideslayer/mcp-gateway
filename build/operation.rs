use super::contract_json_reply;
#[path = "operation_description.rs"]
mod operation_description;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{CatalogError, Service, component_schemas, input_shape, schema};

#[derive(Serialize)]
pub struct Tool {
    pub name: String,
    service_id: String,
    description: String,
    input_schema: Value,
    pub method: String,
    pub path: String,
    read_only: bool,
    json_statuses: Vec<u16>,
}

pub fn parse(document: &Value, service: &Service) -> Result<Vec<Tool>, CatalogError> {
    let paths = document
        .get("paths")
        .ok_or(CatalogError::MissingField { field: "paths" })?;
    let paths = input_shape::object(paths, "paths")?;
    input_shape::components(document)?;
    let schemas = component_schemas::from_openapi_document(document);
    let mut tools = Vec::new();
    for (route, value) in paths {
        let item = input_shape::path_item(route, value)?;
        // Checks the path-level parameters even when no operation uses them.
        schema::input(item, &Map::new(), &schemas).map_err(|source| CatalogError::PathLevel {
            route: route.clone(),
            source: Box::new(source),
        })?;
        for (method_name, value) in item {
            let Some(method) = input_shape::method(method_name) else {
                continue;
            };
            let built =
                operation(service, route, item, value, method, &schemas).map_err(|source| {
                    CatalogError::Operation {
                        method: method.into(),
                        route: route.clone(),
                        source: Box::new(source),
                    }
                })?;
            tools.extend(built);
        }
    }
    Ok(tools)
}

/// Builds the tool for one operation, or `None` when the operation is hidden from MCP.
fn operation(
    service: &Service,
    route: &str,
    item: &Map<String, Value>,
    value: &Value,
    method: &str,
    schemas: &Map<String, Value>,
) -> Result<Option<Tool>, CatalogError> {
    let operation = input_shape::object(value, "operation")?;
    if input_shape::optional_bool(operation, "x-mcp-hide")? == Some(true) {
        return Ok(None);
    }
    tool(service, route, item, operation, method, schemas).map(Some)
}

fn tool(
    service: &Service,
    route: &str,
    item: &Map<String, Value>,
    operation: &Map<String, Value>,
    method: &str,
    schemas: &Map<String, Value>,
) -> Result<Tool, CatalogError> {
    let local = operation
        .get("operationId")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| input_shape::wrong("operationId", "a non-empty string"))?;
    input_shape::optional_string(operation, "summary")?;
    input_shape::optional_string(operation, "description")?;
    let description = operation_description::for_operation(operation, local);
    Ok(Tool {
        name: format!("{}__{local}", service.id),
        service_id: service.id.clone(),
        description,
        input_schema: schema::input(item, operation, schemas)?,
        method: method.into(),
        path: route.into(),
        read_only: input_shape::optional_bool(operation, "x-mcp-read-only")?
            .unwrap_or(method == "GET"),
        json_statuses: contract_json_reply::json_statuses(operation)
            .map_err(CatalogError::JsonStatuses)?,
    })
}

#[cfg(test)]
#[path = "operation_tests.rs"]
mod tests;
