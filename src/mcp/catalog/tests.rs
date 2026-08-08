#[test]
fn canonical_contract_without_mcp_extensions_embeds_an_empty_catalog() {
    let catalog = super::ToolCatalog::from_generated(&Default::default()).unwrap();
    assert!(catalog.list(false).is_empty());
    assert!(catalog.list(true).is_empty());
}
