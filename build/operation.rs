use super::contract_json_reply;
#[path = "operation_description.rs"]
mod operation_description;

use serde::Serialize;
use serde_json::Value;

use super::{CatalogError, Service, component_schemas, schema};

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
        .and_then(Value::as_object)
        .ok_or(CatalogError::MissingPaths)?;
    let schemas = component_schemas::from_openapi_document(document);
    let mut tools = Vec::new();
    for (path, item) in paths {
        let item = item
            .as_object()
            .ok_or_else(|| CatalogError::PathItemNotObject { path: path.clone() })?;
        for (method_name, operation) in item {
            let Some(operation) = operation.as_object() else {
                continue;
            };
            let Some(method) = method(method_name) else {
                continue;
            };
            if operation.get("x-mcp-hide").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            let built =
                tool(service, path, item, operation, method, &schemas).map_err(|source| {
                    CatalogError::Operation {
                        method: method.into(),
                        route: path.clone(),
                        source: Box::new(source),
                    }
                })?;
            tools.push(built);
        }
    }
    Ok(tools)
}

fn tool(
    service: &Service,
    path: &str,
    item: &serde_json::Map<String, Value>,
    operation: &serde_json::Map<String, Value>,
    method: &str,
    schemas: &serde_json::Map<String, Value>,
) -> Result<Tool, CatalogError> {
    let local = operation
        .get("operationId")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or(CatalogError::MissingOperationId)?;
    let description = operation_description::for_operation(operation, local);
    Ok(Tool {
        name: format!("{}__{local}", service.id),
        service_id: service.id.clone(),
        description,
        input_schema: schema::input(item, operation, schemas)?,
        method: method.into(),
        path: path.into(),
        read_only: operation
            .get("x-mcp-read-only")
            .and_then(Value::as_bool)
            .unwrap_or(method == "GET"),
        json_statuses: contract_json_reply::json_statuses(operation)
            .map_err(CatalogError::JsonStatuses)?,
    })
}

fn method(value: &str) -> Option<&'static str> {
    match value {
        "get" => Some("GET"),
        "put" => Some("PUT"),
        "post" => Some("POST"),
        "delete" => Some("DELETE"),
        "patch" => Some("PATCH"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "operation_tests.rs"]
mod tests;
