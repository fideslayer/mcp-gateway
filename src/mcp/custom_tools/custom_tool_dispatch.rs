use http::request::Parts;
use rmcp::model::{CallToolRequestParams, CallToolResult, Tool};

use super::{list_workspaces_service, list_workspaces_tool, workspaces_service, workspaces_tools};
use crate::{auth::AuthenticatedMcpPrincipal, mcp::AppState};

/// Returns the gateway's own tools, which are served directly rather than
/// proxied to a catalog service.
pub(crate) fn custom_tools(can_write: bool) -> Vec<Tool> {
    let mut tools = vec![list_workspaces_tool::tool()];
    tools.extend(workspaces_tools::read_tools());
    if can_write {
        tools.extend(workspaces_tools::write_tools());
    }
    tools
}

/// Finds a custom tool by name, ignoring write eligibility so that an
/// ineligible caller receives a capability error rather than "unknown tool".
pub(crate) fn find_custom_tool(name: &str) -> Option<Tool> {
    custom_tools(true)
        .into_iter()
        .find(|tool| tool.name == name)
}

/// Returns true when the named tool is served by the gateway itself.
pub(crate) fn is_custom_tool(name: &str) -> bool {
    name == list_workspaces_tool::NAME || workspaces_service::handles(name)
}

/// Serves a gateway-owned tool without consulting the proxied catalog.
pub(crate) async fn call_custom_tool(
    state: &AppState,
    parts: &Parts,
    principal: &AuthenticatedMcpPrincipal,
    request: CallToolRequestParams,
) -> CallToolResult {
    if request.name == list_workspaces_tool::NAME {
        return list_workspaces_service::call(state, parts).await;
    }
    workspaces_service::call(
        state,
        parts,
        principal,
        &request.name,
        &request.arguments.unwrap_or_default(),
    )
    .await
}
