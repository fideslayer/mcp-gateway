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
fn upload_run_artifact_is_offered_only_to_write_callers() {
    let catalog = generated_catalog();

    const UPLOAD: &str = "registry__upload_run_artifact";
    let read_only_names: Vec<String> = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .collect();
    assert!(!read_only_names.iter().any(|n| n == UPLOAD));
    assert!(catalog.find_available_tool(false, UPLOAD).is_none());
    assert!(catalog.find_available_tool(true, UPLOAD).is_some());
}

#[test]
fn upload_run_artifact_matches_submit_run_result_shape() {
    let catalog = generated_catalog();
    let upload = catalog
        .find_available_tool(true, "registry__upload_run_artifact")
        .unwrap();
    let submit = catalog
        .find_available_tool(true, "registry__submit_run_result")
        .unwrap();

    assert!(!upload.read_only);
    assert!(upload.requires_workspace_selection);
    assert_eq!(upload.method, submit.method);
    assert_eq!(
        upload.requires_workspace_selection,
        submit.requires_workspace_selection
    );
    assert_eq!(
        serde_json::to_value(upload.tool().annotations).unwrap(),
        serde_json::to_value(submit.tool().annotations).unwrap()
    );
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
