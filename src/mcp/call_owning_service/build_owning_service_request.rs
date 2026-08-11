use serde_json::{Map, Value};

use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use rmcp::ErrorData as McpError;

pub(super) fn endpoint(
    tool: &AvailableMcpTool,
    arguments: &Map<String, Value>,
) -> Result<String, McpError> {
    let mut path = tool.path.clone();
    if let Some(values) = object(arguments, "path") {
        for (name, value) in values {
            path = path.replace(&format!("{{{name}}}"), &scalar(value));
        }
    }
    if path.contains('{') {
        return Err(McpError::invalid_params(
            "Required path parameter missing",
            None,
        ));
    }
    Ok(format!("{}{}", tool.base_url, path))
}

pub(super) fn query(arguments: &Map<String, Value>) -> Vec<(String, String)> {
    object(arguments, "query")
        .into_iter()
        .flat_map(|values| values.iter())
        .map(|(name, value)| (name.clone(), scalar(value)))
        .collect()
}

fn object<'a>(arguments: &'a Map<String, Value>, key: &str) -> Option<&'a Map<String, Value>> {
    arguments.get(key).and_then(Value::as_object)
}

fn scalar(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), Into::into)
}
