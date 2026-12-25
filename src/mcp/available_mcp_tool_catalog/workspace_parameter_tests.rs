use std::collections::BTreeMap;

use super::group_contains_workspace_id;
use crate::AvailableMcpToolCatalog;
use rmcp::model::JsonObject;
use serde_json::{Value, json};

fn generated_catalog() -> AvailableMcpToolCatalog {
    AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap()
}

#[test]
fn detects_workspace_id_in_the_requested_schema_group() {
    let properties: JsonObject = serde_json::from_value(json!({
        "path": { "properties": { "workspace_id": { "type": "string" } } }
    }))
    .expect("test properties should be an object");

    assert!(group_contains_workspace_id(&properties, "path"));
}

#[test]
fn ignores_other_schema_groups() {
    let properties: JsonObject = serde_json::from_value(json!({
        "path": { "properties": { "system_id": { "type": "string" } } },
        "query": { "properties": { "workspace_id": { "type": "string" } } }
    }))
    .expect("test properties should be an object");

    assert!(!group_contains_workspace_id(&properties, "path"));
}

#[test]
fn repository_id_is_an_input_of_the_gate_tools() {
    let catalog = generated_catalog();

    for name in [
        "registry__get_pr_validation",
        "registry__get_not_applicable",
        "registry__start_missing_runs",
    ] {
        let tool = catalog.find_available_tool(true, name).unwrap().tool();
        let schema = Value::Object(tool.input_schema.as_ref().clone());
        assert!(
            schema["properties"]["query"]["properties"]["repository_id"].is_object(),
            "{name} has no repository_id input: {schema}"
        );
    }
    let tool = catalog
        .find_available_tool(true, "registry__record_not_applicable")
        .unwrap()
        .tool();
    let schema = Value::Object(tool.input_schema.as_ref().clone());
    assert!(
        schema["properties"]["body"]["properties"]["repository_id"].is_object(),
        "no repository_id in body: {schema}"
    );
}

#[test]
fn hidden_operations_are_found_for_neither_caller() {
    let catalog = generated_catalog();

    for allow_writes in [false, true] {
        let tool = catalog.find_available_tool(allow_writes, "registry__list_repository_systems");
        assert!(
            tool.is_none(),
            "registry__list_repository_systems is visible to allow_writes={allow_writes}"
        );
    }
}

#[test]
fn upload_run_artifact_is_offered_to_writers() {
    let catalog = generated_catalog();

    assert!(
        catalog
            .find_available_tool(true, "registry__upload_run_artifact")
            .is_some()
    );
}
