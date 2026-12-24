use rmcp::ErrorData as McpError;

use super::tool_error::ToolError;

use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

fn endpoint_with(template: &str, path: serde_json::Value) -> Result<String, McpError> {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = template.into();
    let arguments = serde_json::Map::from_iter([("path".to_owned(), path)]);
    super::build_owning_service_request::endpoint(&tool, &arguments)
        .map_err(ToolError::into_mcp_error)
}

#[test]
fn brace_in_path_name_does_not_change_path_shape() {
    assert_eq!(
        endpoint_with("/{a}/x/{b}", serde_json::json!({ "a}/x/{b": "v" }))
            .unwrap_err()
            .message,
        "Required path parameter missing: a"
    );
}

#[test]
fn unusable_value_is_refused_by_name() {
    assert_eq!(
        endpoint_with("/{a}/x/{b}", serde_json::json!({ "a": ".", "b": "2" }))
            .unwrap_err()
            .message,
        "Path parameter value cannot be used: a. Send a string, number or boolean that is not empty, `.` or `..` and has no tab or line break."
    );
}

#[test]
fn every_placeholder_is_filled_in_template_order() {
    assert_eq!(
        endpoint_with("/{a}/x/{b}", serde_json::json!({ "b": "2", "a": "1" })).unwrap(),
        "https://registry.example/1/x/2"
    );
}

#[test]
fn brace_value_is_not_expanded() {
    assert_eq!(
        endpoint_with("/{a}/x/{b}", serde_json::json!({ "a": "{b}", "b": "2" })).unwrap(),
        "https://registry.example/%7Bb%7D/x/2"
    );
}

#[test]
fn missing_value_is_refused_by_name() {
    assert_eq!(
        endpoint_with("/{a}/x/{b}", serde_json::json!({ "b": "2" }))
            .unwrap_err()
            .message,
        "Required path parameter missing: a"
    );
}

#[test]
fn non_object_path_is_refused_as_a_whole() {
    assert_eq!(
        endpoint_with("/{a}", serde_json::json!("a=1"))
            .unwrap_err()
            .message,
        "path must be an object"
    );
}

#[test]
fn names_outside_the_template_are_ignored() {
    assert_eq!(
        endpoint_with(
            "/items/{id}",
            serde_json::json!({ "id": "1", "extra": "x" })
        )
        .unwrap(),
        "https://registry.example/items/1"
    );
}
