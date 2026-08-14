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
}

#[test]
fn hides_mutating_tools_when_principal_lacks_effective_write_capability() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();

    assert!(
        !names
            .iter()
            .any(|name| name == "registry__post_api_v1_flows")
    );
}
