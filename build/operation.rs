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
            if operation.get("x-mcp-expose").and_then(Value::as_bool) == Some(false) {
                continue;
            }
            tools.push(tool(service, path, item, operation, method)?);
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
        input_schema: schema::input(item, operation)?,
        method: method.into(),
        path: path.into(),
        read_only: method == "GET",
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
mod tests {
    use serde_json::json;

    use super::{Service, parse};

    #[test]
    fn excludes_operations_marked_not_for_mcp() {
        let document = json!({
            "paths": {
                "/hidden": {
                    "post": {
                        "operationId": "hidden",
                        "x-mcp-expose": false
                    }
                },
                "/shown": {
                    "post": {
                        "operationId": "shown"
                    }
                }
            }
        });
        let tools = parse(
            document,
            &Service {
                id: "registry".to_string(),
                spec_path: "registry/openapi.json".to_string(),
            },
        )
        .expect("catalog parses");

        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "registry__shown");
    }
}
