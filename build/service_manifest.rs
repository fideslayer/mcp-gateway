use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::CatalogError;
use super::input_shape;
use super::operation::Tool;
use super::service_manifest_error::ServiceManifestError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Services {
    pub(super) services: Vec<Service>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Service {
    pub(super) id: String,
    pub(super) spec_path: String,
    #[serde(default)]
    pub(super) hidden: BTreeMap<String, String>,
}

/// Removes the tools that the service's `hidden` list names.
/// Fails when a hidden name matches no tool, or when a reason is blank.
pub(super) fn apply_hidden(
    service: &Service,
    tools: &mut Vec<Tool>,
) -> Result<(), ServiceManifestError> {
    for (name, reason) in &service.hidden {
        if reason.trim().is_empty() {
            return Err(ServiceManifestError::EmptyReason {
                service: service.id.clone(),
                operation: name.clone(),
            });
        }
        let tool_name = format!("{}__{name}", service.id);
        let before = tools.len();
        tools.retain(|tool| tool.name != tool_name);
        if tools.len() == before {
            return Err(ServiceManifestError::UnknownOperation {
                service: service.id.clone(),
                operation: name.clone(),
            });
        }
    }
    Ok(())
}

/// The manifest lists at least one service, and each service has an id.
pub(super) fn check_services(manifest: &Path, services: &Services) -> Result<(), CatalogError> {
    let wrong = if services.services.is_empty() {
        input_shape::wrong("services", "a list with at least one service")
    } else if services
        .services
        .iter()
        .any(|service| service.id.is_empty())
    {
        input_shape::wrong("id", "a non-empty string")
    } else {
        return Ok(());
    };
    Err(CatalogError::InFile {
        file: manifest.to_path_buf(),
        source: Box::new(wrong),
    })
}
