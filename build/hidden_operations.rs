use super::operation::Tool;
use super::{CatalogError, Service};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

/// Whether the service's `hidden` list names the operation that made the tool.
pub fn is_hidden(service: &Service, tool: &Tool) -> bool {
    service
        .hidden
        .keys()
        .any(|name| tool.name == format!("{}__{name}", service.id))
}

/// Fails when a `hidden` name matches no operationId in the service's spec.
pub fn check(manifest: &Path, service: &Service, document: &Value) -> Result<(), CatalogError> {
    let ids = operation_ids(document);
    let hidden = &service.hidden;
    let Some(name) = hidden.keys().find(|key| !ids.contains(key.as_str())) else {
        return Ok(());
    };
    Err(CatalogError::UnknownHiddenOperation(
        manifest.to_path_buf(),
        service.id.clone(),
        name.clone(),
    ))
}

fn operation_ids(document: &Value) -> HashSet<&str> {
    document["paths"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, item)| item.as_object())
        .flat_map(|item| item.values())
        .filter_map(|operation| operation.get("operationId")?.as_str())
        .collect()
}
