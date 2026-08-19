use std::collections::BTreeMap;

use super::AvailableMcpToolCatalog;

#[test]
fn exposes_workspace_transfer_operations_with_correct_write_gating() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let read_only_names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect::<Vec<_>>();
    let all_names = catalog
        .list_available_tools(true)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect::<Vec<_>>();

    assert!(read_only_names.contains(&"registry__export_workspace".to_string()));
    assert!(!read_only_names.contains(&"registry__import_workspace".to_string()));
    assert!(all_names.contains(&"registry__import_workspace".to_string()));
    assert!(all_names.contains(&"registry__plan_workspace_import".to_string()));
    assert!(all_names.contains(&"registry__decide_workspace_import".to_string()));
}
