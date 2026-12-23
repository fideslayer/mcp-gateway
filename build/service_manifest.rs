use std::collections::BTreeMap;

use serde::Deserialize;

use super::operation::Tool;
use super::service_manifest_error::ServiceManifestError;

#[derive(Deserialize)]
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

/// Removes the tool that the service's `hidden` list names.
/// Fails when a hidden name matches no tool or more than one tool of the service, or when a reason is blank.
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
        match tools.iter().filter(|tool| tool.name == tool_name).count() {
            0 => {
                return Err(ServiceManifestError::UnknownOperation {
                    service: service.id.clone(),
                    operation: name.clone(),
                });
            }
            1 => tools.retain(|tool| tool.name != tool_name),
            _ => {
                return Err(ServiceManifestError::DuplicateOperation {
                    service: service.id.clone(),
                    operation: name.clone(),
                });
            }
        }
    }
    Ok(())
}
