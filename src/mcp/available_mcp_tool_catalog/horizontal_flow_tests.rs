use std::collections::BTreeMap;

use super::AvailableMcpToolCatalog;

#[test]
fn generated_flow_tools_recommend_horizontal_diagrams_without_direction_constraints() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    for name in [
        "registry__create_flow_after_discovery",
        "registry__update_flow",
    ] {
        let tool = catalog.find_available_tool(true, name).unwrap().tool();
        let field = &tool.input_schema["properties"]["body"]["properties"]["mermaid_flowchart"];
        let shared: serde_json::Value = serde_json::from_str(include_str!(
            "../../../openapi/contracts/registry/openapi.json"
        ))
        .unwrap();
        let source = &field["oneOf"][1];
        assert_eq!(field["oneOf"][0]["type"], "null");
        assert_eq!(source, &shared["components"]["schemas"]["MermaidFlowchart"]);
        assert!(
            !tool
                .description
                .as_deref()
                .unwrap()
                .contains("Prefer horizontal")
        );
        for description in [source["description"].as_str().unwrap()] {
            for expected in [
                "Prefer horizontal Mermaid flowcharts",
                "flowchart LR",
                "flowchart RL",
                "rather than TD/TB/BT",
            ] {
                assert!(description.contains(expected), "{name}: {expected}");
            }
        }
        assert!(source.get("pattern").is_none());
        assert!(source.get("enum").is_none());
    }
}

#[test]
fn generated_catalog_hides_upload_run_artifact_and_keeps_registry_tools() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let names = catalog
        .list_available_tools(true)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect::<Vec<_>>();

    assert!(
        !names
            .iter()
            .any(|name| name == "registry__upload_run_artifact"),
        "registry__upload_run_artifact must be absent: it is listed under hidden in openapi/services.json"
    );
    assert!(
        names.iter().any(|name| name == "registry__get_run"),
        "registry__get_run must be present: the generated catalog is empty or lost its registry tools"
    );
}

#[test]
fn every_hidden_tool_name_is_an_operation_in_its_service_spec() {
    let openapi = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("openapi");
    let text = std::fs::read_to_string(openapi.join("services.json")).unwrap();
    let services: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut checked = 0;
    for service in services["services"].as_array().unwrap() {
        if let Some(hidden) = service["hidden"].as_object() {
            let id = service["id"].as_str().unwrap();
            let spec_path = service["spec_path"].as_str().unwrap();
            let text = std::fs::read_to_string(openapi.join(spec_path)).unwrap();
            let operation_ids = serde_json::from_str::<serde_json::Value>(&text).unwrap()["paths"]
                .as_object()
                .unwrap()
                .values()
                .flat_map(|item| item.as_object().unwrap().values())
                .filter_map(|operation| operation["operationId"].as_str().map(String::from))
                .collect::<Vec<String>>();
            for name in hidden.keys() {
                assert!(
                    operation_ids.contains(name),
                    "service {id}: hidden name {name} is not an operationId in {spec_path}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no hidden tool names were checked");
}
