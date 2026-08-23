use rmcp::model::{CacheScope, ListToolsResult};

use crate::mcp::{
    available_mcp_tool_catalog::AvailableMcpToolCatalog, custom_tools::list_workspaces_tool,
    list_available_mcp_tools::list_available_mcp_tools,
};

pub(super) fn build_result(catalog: &AvailableMcpToolCatalog, can_write: bool) -> ListToolsResult {
    let mut tools = list_available_mcp_tools(catalog, can_write);
    tools.push(list_workspaces_tool::tool());

    ListToolsResult {
        tools,
        // SEP-2549: clients negotiating protocol >= 2026-07-28 require cache
        // directives on list results and reject the response without them.
        // The catalog is per-principal (scope-gated), so it is private and
        // never cached across callers.
        ttl_ms: Some(0),
        cache_scope: Some(CacheScope::Private),
        ..Default::default()
    }
}
