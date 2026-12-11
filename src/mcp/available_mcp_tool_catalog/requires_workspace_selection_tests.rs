use reqwest::Method;

use super::load_available_mcp_tools_from_generated_catalog::requires_workspace_selection;

#[test]
fn only_registry_workspace_list_skips_workspace_selection() {
    assert!(!requires_workspace_selection(
        "registry",
        &Method::GET,
        "/api/v1/workspaces"
    ));
}

#[test]
fn other_services_with_the_same_route_still_require_workspace_selection() {
    assert!(requires_workspace_selection(
        "auth",
        &Method::GET,
        "/api/v1/workspaces"
    ));
}

#[test]
fn registry_writes_and_other_paths_still_require_workspace_selection() {
    assert!(requires_workspace_selection(
        "registry",
        &Method::POST,
        "/api/v1/workspaces"
    ));
    assert!(requires_workspace_selection(
        "registry",
        &Method::GET,
        "/api/v1/systems"
    ));
}
