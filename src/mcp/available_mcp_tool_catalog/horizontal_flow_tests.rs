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
        for description in [
            tool.description.as_deref().unwrap(),
            field["description"].as_str().unwrap(),
        ] {
            for expected in [
                "Prefer horizontal Mermaid flowcharts",
                "flowchart LR",
                "flowchart RL",
                "rather than TD/TB/BT",
            ] {
                assert!(description.contains(expected), "{name}: {expected}");
            }
        }
        assert!(field.get("pattern").is_none());
        assert!(field.get("enum").is_none());
    }
}
