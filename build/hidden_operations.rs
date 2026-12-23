use super::Service;
use super::hidden_operations_error::HiddenError;
use super::operation::Tool;

/// Removes the tools that the service's `hidden` list names.
/// Fails when a hidden name matches no tool of the service, or when a reason is blank.
pub fn remove(service: &Service, tools: &mut Vec<Tool>) -> Result<(), HiddenError> {
    for (name, reason) in &service.hidden {
        if reason.trim().is_empty() {
            return Err(HiddenError::EmptyReason {
                service: service.id.clone(),
                operation: name.clone(),
            });
        }
        let tool_name = format!("{}__{name}", service.id);
        let Some(index) = tools.iter().position(|tool| tool.name == tool_name) else {
            return Err(HiddenError::UnknownOperation {
                service: service.id.clone(),
                operation: name.clone(),
            });
        };
        tools.remove(index);
    }
    Ok(())
}
