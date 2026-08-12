use std::collections::BTreeMap;

use super::AvailableMcpToolCatalog;

#[test]
fn loads_read_only_and_mutating_tools_from_generated_mcp_tool_catalog() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let read_only_names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();
    let all_names = catalog
        .list_available_tools(true)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();

    assert!(
        read_only_names
            .iter()
            .any(|name| name == "registry__get_api_v1_flows")
    );
    assert!(
        all_names
            .iter()
            .any(|name| name == "registry__post_api_v1_flows")
    );
    let systems = catalog
        .list_available_tools(false)
        .into_iter()
        .find(|tool| tool.name == "registry__get_api_v1_systems")
        .expect("list systems tool generated from the Registry contract");
    assert!(systems.input_schema["properties"]["workspace_id"].is_object());
    assert!(
        systems.input_schema["required"]
            .as_array()
            .is_some_and(|values| values.contains(&serde_json::json!("workspace_id")))
    );
}
