use std::collections::BTreeMap;

use serde_json::json;

use super::{audit::audit_schema, export};
use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpToolCatalog,
    server_handler::list_tools::build_result::build_result,
};

#[test]
fn export_preserves_both_production_lists_and_contract_coverage() {
    let value = export().expect("export");
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_owned(),
        "http://127.0.0.1:1".to_owned(),
    )]))
    .expect("catalog");
    for (profile, can_write) in [("read_only", false), ("read_write", true)] {
        assert_eq!(
            value["profiles"][profile],
            serde_json::to_value(build_result(&catalog, can_write)).expect("serialize")
        );
    }
    let tools = value["profiles"]["read_write"]["tools"]
        .as_array()
        .expect("tools");
    assert_eq!(
        tools.len(),
        value["contracts"].as_object().expect("contracts").len()
    );
    assert_eq!(
        value["contracts"]["registry__list_systems"]["output"]["type"],
        "array"
    );
    assert!(!value["contract_gaps"].as_array().expect("gaps").is_empty());
    assert!(tools.iter().all(|t| t.get("outputSchema").is_none()));
    assert_eq!(
        value["wire_examples"]["service_error"]["content"][0]["text"],
        "Service request failed (HTTP 500): the FidesLayer service did not complete the request"
    );
}

#[test]
fn reports_unconstrained_and_unresolved_contracts() {
    let mut gaps = Vec::new();
    audit_schema(
        &json!({"type":"object"}),
        &json!({}),
        "#",
        &mut Vec::new(),
        &mut gaps,
        "example",
    );
    audit_schema(
        &json!({"$ref":"#/missing"}),
        &json!({}),
        "#",
        &mut Vec::new(),
        &mut gaps,
        "example",
    );
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0]["reason"], "unconstrained_object");
    assert_eq!(gaps[1]["reason"], "unresolved_ref");
}
