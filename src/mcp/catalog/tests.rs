use std::collections::BTreeMap;

#[test]
fn canonical_contract_without_mcp_extensions_embeds_its_read_only_operations() {
    let catalog = super::ToolCatalog::from_generated(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let read_only_names = catalog
        .list(false)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();
    let all_names = catalog
        .list(true)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();

    assert!(
        read_only_names
            .iter()
            .any(|name| name == "registry__get_api_flows")
    );
    assert!(
        all_names
            .iter()
            .any(|name| name == "registry__post_api_flows")
    );
}
