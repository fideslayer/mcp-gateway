use serde_json::{Map, Value};

use super::path_parameter_error::PathParameterError;
use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

pub(super) fn endpoint(
    tool: &AvailableMcpTool,
    arguments: &Map<String, Value>,
) -> Result<String, PathParameterError> {
    let values = object(arguments, "path");
    let mut path = String::new();
    let mut rest = tool.path.as_str();
    while let Some((literal, after)) = rest.split_once('{') {
        let Some((name, tail)) = after.split_once('}') else {
            break;
        };
        let value = values
            .and_then(|values| values.get(name))
            .ok_or_else(|| PathParameterError::Missing(name.to_owned()))?;
        path.push_str(literal);
        path.push_str(&path_segment(name, &scalar(value))?);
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

fn path_segment(name: &str, value: &str) -> Result<String, PathParameterError> {
    if value.is_empty() {
        return Err(PathParameterError::Empty(name.to_owned()));
    }
    if matches!(value, "." | "..") {
        return Err(PathParameterError::DotSegment(name.to_owned()));
    }
    if value.contains(['\t', '\r', '\n']) {
        return Err(PathParameterError::LineBreakOrTab(name.to_owned()));
    }
    Ok(encode_segment(value))
}

/// Percent-encodes each byte that could end or split a path segment.
fn encode_segment(value: &str) -> String {
    value.bytes().fold(String::new(), |mut encoded, byte| {
        if byte.is_ascii_graphic() && !b"\"#<>?`{}/%\\".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
        encoded
    })
}
