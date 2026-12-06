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

#[test]
fn exposes_workspace_discovery_without_requiring_a_workspace_selection() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();

    let tool = catalog
        .find_available_tool(false, "registry__list_workspaces")
        .expect("workspace discovery tool");

    assert!(
        tool.tool().input_schema["properties"]
            .get("workspace_id")
            .is_none()
    );
    assert!(
        tool.tool()
            .input_schema
            .get("required")
            .is_none_or(|required| {
                !required
                    .as_array()
                    .expect("workspace discovery required schema")
                    .contains(&serde_json::Value::String("workspace_id".into()))
            })
    );
}

#[test]
fn workspace_transfer_tools_select_the_workspace_from_the_path_and_inline_body_schemas() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let export = catalog
        .find_available_tool(false, "registry__export_workspace")
        .expect("export tool")
        .tool();
    let decision = catalog
        .find_available_tool(true, "registry__decide_workspace_import")
        .expect("decision tool")
        .tool();

    assert_eq!(
        export.input_schema["required"],
        serde_json::json!(["path"]),
        "path.workspace_id already selects the workspace"
    );
    assert_eq!(
        export.input_schema["properties"]["path"]["required"],
        serde_json::json!(["workspace_id"])
    );
    assert_eq!(
        decision.input_schema["properties"]["body"]["properties"]["decision"]["enum"],
        serde_json::json!(["approve", "deny"])
    );
    for tool in catalog.list_available_tools(true) {
        assert!(
            !serde_json::to_string(&tool.input_schema)
                .unwrap()
                .contains("$ref"),
            "{} must not expose unresolved references",
            tool.name
        );
    }
}
