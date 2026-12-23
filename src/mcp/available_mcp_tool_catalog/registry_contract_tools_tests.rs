use std::collections::BTreeMap;

use serde_json::Value;

use super::AvailableMcpToolCatalog;

fn generated_catalog() -> AvailableMcpToolCatalog {
    AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap()
}

#[test]
fn upload_run_artifact_is_hidden_from_every_caller() {
    let catalog = generated_catalog();

    for allow_writes in [false, true] {
        let tool = catalog.find_available_tool(allow_writes, "registry__upload_run_artifact");
        assert!(tool.is_none());
    }
}

#[test]
fn gate_tools_accept_repository_id_in_the_query_group() {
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
}

#[test]
fn many_repository_tools_follow_their_write_gating() {
    let catalog = generated_catalog();

    let list = catalog.find_available_tool(false, "registry__list_system_github_repositories");
    assert!(list.is_some());
    for name in [
        "registry__put_system_github_repository",
        "registry__delete_system_github_repository",
    ] {
        assert!(catalog.find_available_tool(false, name).is_none(), "{name}");
        assert!(catalog.find_available_tool(true, name).is_some(), "{name}");
    }
}

#[test]
fn record_not_applicable_takes_repository_id_in_its_body() {
    let catalog = generated_catalog();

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
