use super::path_parameter_error::PathParameterError;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

fn item_endpoint(id: &str) -> Result<String, PathParameterError> {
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
fn refuses_dot_segments_as_path_values() {
    assert!(matches!(
        item_endpoint(".").unwrap_err(),
        PathParameterError::DotSegment(name) if name == "id"
    ));
    assert!(matches!(
        item_endpoint("..").unwrap_err(),
        PathParameterError::DotSegment(name) if name == "id"
    ));
    assert!(matches!(
        item_endpoint("").unwrap_err(),
        PathParameterError::Empty(name) if name == "id"
    ));
    assert!(matches!(
        item_endpoint("a\tb").unwrap_err(),
        PathParameterError::LineBreakOrTab(name) if name == "id"
    ));
}
