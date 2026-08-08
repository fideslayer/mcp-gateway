use reqwest::Method;
use serde_json::{Map, Value};

use crate::config::OpenApiService;

use super::{CatalogError, CatalogTool, schema, tool};

pub(super) async fn load(
    client: &reqwest::Client,
    service: &OpenApiService,
) -> Result<Vec<CatalogTool>, CatalogError> {
    let document = match (&service.spec_url, &service.spec_path) {
        (Some(url), None) => {
            client
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?
        }
        (None, Some(path)) => serde_json::from_slice(&tokio::fs::read(path).await?)?,
        _ => unreachable!("validated OpenAPI service source"),
    };
    parse(document, service)
}

pub(super) fn parse(
    document: Value,
    service: &OpenApiService,
) -> Result<Vec<CatalogTool>, CatalogError> {
    let paths = document
        .get("paths")
        .and_then(Value::as_object)
        .ok_or(CatalogError::MissingPaths)?;
    let mut tools = Vec::new();
    for (path, item) in paths {
        let item = item
            .as_object()
            .ok_or(CatalogError::InvalidSchema("path item must be an object"))?;
        for (method, operation) in item {
            let Some(method) = http_method(method) else {
                continue;
            };
            let Some(operation) = operation.as_object() else {
                continue;
            };
            let Some(metadata) = operation.get("x-mcp").and_then(Value::as_object) else {
                continue;
            };
            tools.push(build(service, path, item, operation, metadata, method)?);
        }
    }
    Ok(tools)
}

fn build(
    service: &OpenApiService,
    path: &str,
    item: &Map<String, Value>,
    operation: &Map<String, Value>,
    metadata: &Map<String, Value>,
    method: Method,
) -> Result<CatalogTool, CatalogError> {
    let local_name = metadata
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or(CatalogError::MissingName)?;
    let description = metadata
        .get("description")
        .and_then(Value::as_str)
        .or_else(|| operation.get("summary").and_then(Value::as_str))
        .unwrap_or(local_name);
    let read_only = metadata
        .get("readOnly")
        .and_then(Value::as_bool)
        .unwrap_or(method == Method::GET);
    let name = format!("{}__{local_name}", service.id);
    Ok(tool(
        name,
        description.into(),
        schema::input_schema(operation, item)?,
        service,
        method,
        path.into(),
        read_only,
    ))
}

fn http_method(value: &str) -> Option<Method> {
    match value {
        "get" => Some(Method::GET),
        "put" => Some(Method::PUT),
        "post" => Some(Method::POST),
        "delete" => Some(Method::DELETE),
        "patch" => Some(Method::PATCH),
        _ => None,
    }
}
