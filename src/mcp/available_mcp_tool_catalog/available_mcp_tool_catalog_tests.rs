use std::collections::{BTreeMap, BTreeSet};

use super::AvailableMcpToolCatalog;

#[test]
fn exposes_every_registry_flow_execution_and_report_operation_with_correct_write_gating() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let read_only_names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .filter(|name| name.starts_with("registry__"))
        .collect::<BTreeSet<_>>();
    let all_names = catalog
        .list_available_tools(true)
        .into_iter()
        .map(|tool| tool.name.into_owned())
        .filter(|name| name.starts_with("registry__"))
        .collect::<BTreeSet<_>>();
    let expected_read_only = BTreeSet::from([
        "registry__get_evidence".to_string(),
        "registry__get_flow".to_string(),
        "registry__get_flow_evidence_requirements".to_string(),
        "registry__get_report".to_string(),
        "registry__get_run".to_string(),
        "registry__list_flow_versions".to_string(),
        "registry__list_flows".to_string(),
        "registry__list_report_versions".to_string(),
        "registry__list_reports".to_string(),
        "registry__list_runs".to_string(),
        "registry__list_run_suites".to_string(),
    ]);
    let expected_mutations = BTreeSet::from([
        "registry__archive_run".to_string(),
        "registry__create_flow_after_discovery".to_string(),
        "registry__create_flow_version".to_string(),
        "registry__create_report".to_string(),
        "registry__create_report_version".to_string(),
        "registry__create_run".to_string(),
        "registry__accept_plan_area_flow".to_string(),
        "registry__create_run_for_flow".to_string(),
        "registry__delete_flow".to_string(),
        "registry__delete_report".to_string(),
        "registry__delete_run".to_string(),
        "registry__draft_plan_area_flow".to_string(),
        "registry__execute_run".to_string(),
        "registry__put_flow_evidence_requirements".to_string(),
        "registry__review_run".to_string(),
        "registry__rerun_miss_review".to_string(),
        "registry__set_run_plan".to_string(),
        "registry__start_missing_runs".to_string(),
        "registry__create_run_suite".to_string(),
        "registry__start_run_suite_runs".to_string(),
        "registry__stop_run".to_string(),
        "registry__submit_run_result".to_string(),
        "registry__unarchive_run".to_string(),
        "registry__update_flow".to_string(),
        "registry__update_report".to_string(),
        "registry__update_run".to_string(),
        "registry__upload_run_artifact".to_string(),
    ]);

    assert!(expected_read_only.is_subset(&read_only_names));
    assert!(!read_only_names.contains("registry__submit_run_result"));
    assert_eq!(
        expected_read_only
            .union(&expected_mutations)
            .collect::<BTreeSet<_>>(),
        all_names
            .iter()
            .filter(|name| {
                name.contains("flow")
                    || name.contains("run")
                    || name.contains("report")
                    || name.contains("evidence")
            })
            .collect()
    );
}

#[test]
fn hides_mutating_tools_when_principal_lacks_effective_write_capability() {
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .unwrap();
    let names = catalog
        .list_available_tools(false)
        .into_iter()
        .map(|tool| tool.name)
        .collect::<Vec<_>>();

    assert!(!names.iter().any(|name| name == "registry__create_flow"));
}
