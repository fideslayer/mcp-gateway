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
        // The contract does not fix the order of the `oneOf` choices.
        let choices = field["oneOf"].as_array().unwrap();
        assert_eq!(choices.len(), 2);
        assert!(choices.iter().any(|choice| choice["type"] == "null"));
        let source = choices.iter().find(|choice| choice["type"] != "null");
        let source = source.unwrap();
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
