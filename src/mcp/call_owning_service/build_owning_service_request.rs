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
            let segment = path_segment(name, &scalar(value))?;
            path = path.replace(&format!("{{{name}}}"), &segment);
        }
    }
    if let Some(parameter) = missing_path_parameter(&path) {
        return Err(McpError::invalid_params(
            format!("Required path parameter missing: {parameter}"),
            None,
        ));
    }
    Ok(format!("{}{}", tool.base_url, path))
}

pub(super) fn missing_path_parameter(path: &str) -> Option<&str> {
    path.strip_prefix(path.split('{').next()?)?
        .strip_prefix('{')?
        .split_once('}')
        .map(|(parameter, _)| parameter)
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

fn path_segment(name: &str, value: &str) -> Result<String, McpError> {
    // `push` drops `.`, `..` and tab/CR/LF silently, so refuse them first.
    if value.is_empty() || matches!(value, "." | "..") || value.contains(['\t', '\r', '\n']) {
        return Err(McpError::invalid_params(
            format!("Invalid path parameter: {name}"),
            None,
        ));
    }
    let mut url = url::Url::parse("http://localhost/")
        .map_err(|error| McpError::internal_error(error.to_string(), None))?;
    url.path_segments_mut()
        .map_err(|()| McpError::internal_error("base URL has no path segments", None))?
        .push(value);
    Ok(url.path().trim_start_matches('/').to_owned())
}
