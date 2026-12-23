use std::collections::BTreeMap;

use super::{available_mcp_tool, requested_available_mcp_tool};
use crate::mcp::available_mcp_tool_catalog::AvailableMcpToolCatalog;

fn catalog() -> AvailableMcpToolCatalog {
    AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
        "registry".to_string(),
        "http://registry.test".to_string(),
    )]))
    .expect("generated catalog loads")
}

#[test]
fn returns_read_only_tool_by_name() {
    let tool = available_mcp_tool(&catalog(), "registry__get_run").expect("read-only tool");

    assert_eq!(tool.name.as_ref(), "registry__get_run");
}

#[test]
fn hides_mutating_tool_from_unprivileged_lookup() {
    assert!(available_mcp_tool(&catalog(), "registry__create_run").is_none());
}

#[test]
fn returns_mutating_tool_for_privileged_call_lookup() {
    let catalog = catalog();
    let tool = requested_available_mcp_tool(&catalog, "registry__create_run", true)
        .expect("privileged mutation lookup should succeed");

    assert_eq!(tool.name, "registry__create_run");
}

#[test]
fn returns_none_for_unknown_tool() {
    assert!(available_mcp_tool(&catalog(), "registry__unknown").is_none());
}
