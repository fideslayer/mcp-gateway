use serde_json::json;

use super::{
    authorize_mutation::authorization_request,
    available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
};

#[test]
fn maps_a_generated_mutation_to_an_explicit_authorization_request() {
    let request = authorization_request(
        &mutating_available_mcp_tool("http://registry.test".into()),
        "workspace_456",
    );

    assert_eq!(
        serde_json::to_value(request).unwrap(),
        json!({
            "action": "write",
            "resource": {
                "resource_type": "test",
                "resource_id": "test__write",
                "workspace_id": "workspace_456"
            }
        })
    );
}

#[test]
fn maps_delete_operations_to_delete_authorization_actions() {
    let mut tool = mutating_available_mcp_tool("http://registry.test".into());
    tool.method = reqwest::Method::DELETE;

    assert_eq!(
        authorization_request(&tool, "workspace_456").action,
        "delete"
    );
}
