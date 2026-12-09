use std::collections::{BTreeMap, BTreeSet};

use super::AvailableMcpToolCatalog;

#[test]
fn exposes_not_applicable_switch_and_record_with_write_gating() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let read_only_names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect::<BTreeSet<_>>();
    let all_names = catalog
        .list_available_tools(true)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect::<BTreeSet<_>>();

    assert!(read_only_names.contains("registry__get_not_applicable_setting"));
    assert!(!read_only_names.contains("registry__put_not_applicable_setting"));
    assert!(!read_only_names.contains("registry__record_not_applicable"));
    assert!(all_names.contains("registry__put_not_applicable_setting"));
    assert!(all_names.contains("registry__record_not_applicable"));

    let record = catalog
        .find_available_tool(true, "registry__record_not_applicable")
        .unwrap()
        .tool();
    let description = record.description.as_deref().unwrap();
    assert!(description.contains("list_flows"), "{description}");
    assert!(description.contains("Use this only after"), "{description}");
}
