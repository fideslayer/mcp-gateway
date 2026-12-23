use rmcp::ErrorData as McpError;

use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

fn item_endpoint(id: &str) -> Result<String, McpError> {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = "/items/{id}".into();
    let arguments = serde_json::from_value(serde_json::json!({ "path": { "id": id } })).unwrap();
    super::build_owning_service_request::endpoint(&tool, &arguments)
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
        assert_eq!(
            item_endpoint(value).unwrap_err().message,
            "Path parameter value cannot be used: id"
        );
    }
}

#[test]
fn unusable_value_message_does_not_contain_the_value() {
    let message = item_endpoint("a\tb").unwrap_err().message;

    assert_eq!(message, "Path parameter value cannot be used: id");
    assert!(!message.contains("a\tb"), "{message}");
}

#[test]
fn missing_value_is_refused_by_name() {
    let mut tool = read_only_available_mcp_tool("https://registry.example".into());
    tool.path = "/items/{id}".into();
    let arguments = serde_json::Map::new();
    let error = super::build_owning_service_request::endpoint(&tool, &arguments).unwrap_err();

    assert_eq!(error.message, "Required path parameter missing: id");
}
