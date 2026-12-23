use super::operation::Tool;
use super::{CatalogError, Service};
use std::path::Path;

/// Removes the tools that the service's `hidden` list names.
/// Fails when a hidden name matches no tool of the service.
pub fn remove(
    manifest: &Path,
    service: &Service,
    tools: &mut Vec<Tool>,
) -> Result<(), CatalogError> {
    for name in service.hidden.keys() {
        let tool_name = format!("{}__{name}", service.id);
        let Some(index) = tools.iter().position(|tool| tool.name == tool_name) else {
            return Err(CatalogError::UnknownHiddenOperation(format!(
                "{}: service {} hides {name}, which is not an exposed operation of this service; remove or rename it",
                manifest.display(),
                service.id
            )));
        };
        tools.remove(index);
    }
    Ok(())
}
