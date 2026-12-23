use serde_json::{Map, Value};

use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;
use rmcp::ErrorData as McpError;

pub(super) fn endpoint(
    tool: &AvailableMcpTool,
    arguments: &Map<String, Value>,
) -> Result<String, McpError> {
    if arguments.get("path").is_some_and(|path| !path.is_object()) {
        return Err(McpError::invalid_params("path must be an object", None));
    }
    let values = object(arguments, "path");
    let mut path = String::new();
    let mut rest = tool.path.as_str();
    while let Some((literal, after)) = rest.split_once('{') {
        let Some((name, tail)) = after.split_once('}') else {
            break;
        };
        let value = values
            .and_then(|values| values.get(name))
            .ok_or_else(|| missing_path_value(name))?;
        let segment = path_segment(value).ok_or_else(|| unusable_path_value(name))?;
        path.push_str(literal);
        path.push_str(&segment);
        rest = tail;
    }
    path.push_str(rest);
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

/// Encodes one value as one path segment. `None` means no usable value.
fn path_segment(value: &Value) -> Option<String> {
    if matches!(value, Value::Null | Value::Array(_) | Value::Object(_)) {
        return None;
    }
    let text = scalar(value);
    // `push` drops `.`, `..` and tab/CR/LF silently, so they are refused first.
    if text.is_empty() || matches!(text.as_str(), "." | "..") || text.contains(['\t', '\r', '\n']) {
        return None;
    }
    let mut url = url::Url::parse("http://localhost/").ok()?;
    url.path_segments_mut().ok()?.push(&text);
    Some(url.path().trim_start_matches('/').to_owned())
}

fn missing_path_value(name: &str) -> McpError {
    McpError::invalid_params(format!("Required path parameter missing: {name}"), None)
}

fn unusable_path_value(name: &str) -> McpError {
    McpError::invalid_params(
        format!(
            "Path parameter value cannot be used: {name}. Send a string, number or boolean that is not empty, `.` or `..` and has no tab or line break."
        ),
        None,
    )
}
