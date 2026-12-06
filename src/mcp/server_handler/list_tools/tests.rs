use rmcp::model::CacheScope;

use crate::mcp::available_mcp_tool_catalog::AvailableMcpToolCatalog;

use super::build_result::build_result;

#[test]
fn lists_private_non_cacheable_tools_including_workspace_discovery() {
    let result = build_result(&AvailableMcpToolCatalog::default(), false);

    assert!(
        result
            .tools
            .iter()
            .any(|tool| tool.name.as_ref() == "fideslayer_list_workspaces")
    );
    assert_eq!(Some(0), result.ttl_ms);
    assert_eq!(Some(CacheScope::Private), result.cache_scope);
}

#[test]
fn workspace_discovery_advertises_read_only_on_the_mcp_wire() {
    let result = build_result(&AvailableMcpToolCatalog::default(), false);
    let json = serde_json::to_value(result).expect("serialize");
    let tool = json["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .find(|tool| tool["name"] == "fideslayer_list_workspaces")
        .expect("workspace discovery tool");
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
}

#[test]
fn serializes_cache_directives_with_mcp_wire_names() {
    let result = build_result(&AvailableMcpToolCatalog::default(), false);

    let json = serde_json::to_value(result).expect("serialize");
    assert_eq!(json["ttlMs"], 0);
    assert_eq!(json["cacheScope"], "private");
}
