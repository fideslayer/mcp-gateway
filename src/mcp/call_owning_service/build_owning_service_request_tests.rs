#[test]
fn caller_cannot_select_a_service_destination() {
    use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;
    let tool = read_only_available_mcp_tool("https://registry.example".into());
    let arguments = serde_json::from_value(serde_json::json!({
        "base_url": "https://attacker.example", "url": "https://attacker.example",
        "endpoint": "https://attacker.example", "headers": {"authorization": "spoofed"}
    }))
    .unwrap();
    assert_eq!(
        super::build_owning_service_request::endpoint(&tool, &arguments).unwrap(),
        "https://registry.example/items"
    );
}

#[test]
fn missing_path_parameter_names_the_first_unsubstituted_parameter() {
    assert_eq!(
        super::build_owning_service_request::missing_path_parameter(
            "/api/v1/systems/{system_id}/members/{user_id}",
        ),
        Some("system_id")
    );
}

#[test]
fn query_serializes_scalar_values_and_ignores_malformed_query_input() {
    let arguments = serde_json::from_value(serde_json::json!({
        "query": { "enabled": true, "limit": 2, "name": "runs" },
    }))
    .expect("object arguments");

    assert_eq!(
        super::build_owning_service_request::query(&arguments),
        vec![
            ("enabled".into(), "true".into()),
            ("limit".into(), "2".into()),
            ("name".into(), "runs".into()),
        ]
    );

    let malformed =
        serde_json::from_value(serde_json::json!({ "query": [] })).expect("object arguments");
    assert!(super::build_owning_service_request::query(&malformed).is_empty());
}
