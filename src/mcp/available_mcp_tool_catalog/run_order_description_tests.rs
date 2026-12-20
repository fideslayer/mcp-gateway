use std::collections::BTreeMap;

use super::AvailableMcpToolCatalog;

#[test]
fn run_tools_describe_the_plan_order_to_agents() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    for name in [
        "registry__create_run_for_flow",
        "registry__set_run_plan",
        "registry__execute_run",
        "registry__submit_run_result",
        "registry__review_run",
    ] {
        let tool = catalog.find_available_tool(true, name).unwrap().tool();
        let description = tool.description.as_deref().unwrap();
        assert!(
            description.contains(
                "create_run_for_flow -> set_run_plan -> execute_run -> submit_run_result -> review_run"
            ),
            "{name}: {description}"
        );
    }
}
