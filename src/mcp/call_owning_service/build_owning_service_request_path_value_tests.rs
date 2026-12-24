use rmcp::ErrorData as McpError;

use super::tool_error::ToolError;
use serde_json::json;

use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

const UNUSABLE: &str = "Path parameter value cannot be used: id. Send a string, number or boolean that is not empty, `.` or `..` and has no tab or line break.";

fn item_endpoint(id: &str) -> Result<String, McpError> {
    item_value(&serde_json::json!(id))
}

fn item_value(id: &serde_json::Value) -> Result<String, McpError> {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = "/items/{id}".into();
    let arguments = serde_json::from_value(serde_json::json!({ "path": { "id": id } })).unwrap();
    super::build_owning_service_request::endpoint(&tool, &arguments)
        .map_err(ToolError::into_mcp_error)
}

#[test]
fn path_values_encode_as_one_segment() {
    assert_eq!(
        item_endpoint("abc-123").unwrap(),
        "https://registry.example/items/abc-123"
    );
    assert_eq!(
        item_endpoint("a/b").unwrap(),
        "https://registry.example/items/a%2Fb"
    );
    assert_eq!(
        item_endpoint("../x").unwrap(),
        "https://registry.example/items/..%2Fx"
    );
    assert_eq!(
        item_endpoint("a?b#c").unwrap(),
        "https://registry.example/items/a%3Fb%23c"
    );
    assert_eq!(
        item_endpoint("%2f").unwrap(),
        "https://registry.example/items/%252f"
    );
}

#[test]
fn backslash_value_stays_one_segment() {
    assert_eq!(
        item_endpoint(r"a\b").unwrap(),
        "https://registry.example/items/a%5Cb"
    );
}

#[test]
fn percent_encoded_dot_value_stays_one_segment() {
    assert_eq!(
        item_endpoint("%2e%2e").unwrap(),
        "https://registry.example/items/%252e%252e"
    );
}

#[test]
fn refuses_unusable_values_by_name() {
    for value in [".", "..", "", "a\tb", "a\rb", "a\nb"] {
        assert_eq!(item_endpoint(value).unwrap_err().message, UNUSABLE);
    }
}

#[test]
fn unusable_value_message_does_not_contain_the_value() {
    let message = item_endpoint("a\tb").unwrap_err().message;

    assert_eq!(message, UNUSABLE);
    assert!(!message.contains("a\tb"), "{message}");
}

#[test]
fn missing_value_is_refused_by_name() {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = "/items/{id}".into();
    let arguments = serde_json::Map::new();
    let error = super::build_owning_service_request::endpoint(&tool, &arguments).unwrap_err();

    assert_eq!(error.to_string(), "Required path parameter missing: id");
}

#[test]
fn encodes_number_and_boolean_values() {
    let number = item_value(&json!(42)).unwrap();
    let boolean = item_value(&json!(true)).unwrap();
    assert_eq!(number, "https://registry.example/items/42");
    assert_eq!(boolean, "https://registry.example/items/true");
}

#[test]
fn refuses_null_object_and_array_values_by_name() {
    for value in [json!(null), json!({ "sig": "x" }), json!(["x"])] {
        assert_eq!(item_value(&value).unwrap_err().message, UNUSABLE);
    }
}
