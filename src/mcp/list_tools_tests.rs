use rmcp::model::CacheScope;

use super::{available_mcp_tool_catalog::AvailableMcpToolCatalog, list_tools::list_tools};

#[test]
fn lists_private_non_cacheable_tools_including_workspace_discovery() {
    let result = list_tools(&AvailableMcpToolCatalog::default(), false);

    assert!(
        result
            .tools
            .iter()
            .any(|tool| tool.name.as_ref() == "fideslayer_list_workspaces")
    );
    assert_eq!(Some(0), result.ttl_ms);
    assert_eq!(Some(CacheScope::Private), result.cache_scope);
}
