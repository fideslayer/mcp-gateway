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

#[test]
fn padded_name_is_not_quoted_as_a_missing_tool() {
    let error = requested_available_mcp_tool(&catalog(), "registry__get_run ", false)
        .expect_err("a padded name is not an exact tool name");
    assert_eq!(
        error.message,
        "Tool not found: the requested tool. Use tools/list to list the tools."
    );
}

#[test]
fn unknown_and_write_only_tools_get_the_same_named_error() {
    let catalog = catalog();
    let unknown = requested_available_mcp_tool(&catalog, "registry__unknown", false)
        .expect_err("unknown tool is rejected");
    let write_only = requested_available_mcp_tool(&catalog, "registry__create_run", false)
        .expect_err("write-only tool is hidden from a read-only caller");

    assert_eq!(
        unknown.message,
        "Tool not found: 'registry__unknown'. Use tools/list to list the tools."
    );
    assert_eq!(
        write_only.message,
        "Tool not found: 'registry__create_run'. Use tools/list to list the tools."
    );
}
