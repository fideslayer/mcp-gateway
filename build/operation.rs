use serde::Serialize;
use serde_json::Value;

use super::{Service, schema};

#[derive(Serialize)]
pub struct Tool {
    pub name: String,
    service_id: String,
    description: String,
    input_schema: Value,
    method: String,
    path: String,
    read_only: bool,
}

pub fn parse(document: Value, service: &Service) -> Result<Vec<Tool>, String> {
    let paths = document
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("OpenAPI document has no paths object")?;
    let schemas = document
        .pointer("/components/schemas")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut tools = Vec::new();
    for (path, item) in paths {
        let item = item.as_object().ok_or("path item must be an object")?;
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
            tools.push(tool(service, path, item, operation, method, &schemas)?);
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
) -> Result<Tool, String> {
    let local = operation
        .get("operationId")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or("operationId must be a non-empty string")?;
    let description = operation
        .get("summary")
        .and_then(Value::as_str)
        .or_else(|| operation.get("description").and_then(Value::as_str))
        .unwrap_or(local);
    Ok(Tool {
        name: format!("{}__{local}", service.id),
        service_id: service.id.clone(),
        description: description.into(),
        input_schema: schema::input(item, operation, schemas)?,
        method: method.into(),
        path: path.into(),
        read_only: operation
            .get("x-mcp-read-only")
            .and_then(Value::as_bool)
            .unwrap_or(method == "GET"),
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
