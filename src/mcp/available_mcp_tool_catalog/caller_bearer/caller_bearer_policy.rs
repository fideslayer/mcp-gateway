use reqwest::Method;

use crate::mcp::available_mcp_tool_catalog::requires_workspace_selection::requires_workspace_selection;

/// Returns (requires workspace selection, proxies caller bearer to Auth Service).
/// Only these Registry routes call `proxy_workspace_request` for workspace data.
pub(crate) fn caller_bearer_policy(service_id: &str, method: &Method, path: &str) -> (bool, bool) {
    let proxied = service_id == "registry"
        && [
            (Method::GET, "/api/v1/workspaces/{workspace_id}"),
            (Method::PATCH, "/api/v1/workspaces/{workspace_id}"),
            (Method::POST, "/api/v1/workspaces/{workspace_id}/archive"),
            (Method::GET, "/api/v1/workspaces/{workspace_id}/memberships"),
            (
                Method::POST,
                "/api/v1/workspaces/{workspace_id}/memberships",
            ),
            (
                Method::PATCH,
                "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
            ),
            (
                Method::DELETE,
                "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
            ),
        ]
        .iter()
        .any(|(route_method, route_path)| route_method == method && *route_path == path);
    (
        requires_workspace_selection(service_id, method, path),
        proxied,
    )
}
