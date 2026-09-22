use std::collections::BTreeMap;

use super::AvailableMcpToolCatalog;

#[test]
fn registry_list_runs_documents_optional_system_and_flow_query_filters() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let tool = catalog
        .find_available_tool(true, "registry__list_runs")
        .unwrap()
        .tool();

    assert_eq!(
        tool.input_schema["properties"]["query"]["properties"]["system_id"]["type"],
        "string"
    );
    assert_eq!(
        tool.input_schema["properties"]["query"]["properties"]["flow_id"]["type"],
        "string"
    );

    let query_required = &tool.input_schema["properties"]["query"]["required"];
    assert!(
        query_required.is_null()
            || !query_required
                .as_array()
                .unwrap()
                .iter()
                .any(|name| name == "system_id" || name == "flow_id"),
        "system_id and flow_id must stay optional"
    );
}
