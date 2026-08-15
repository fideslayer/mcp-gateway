use http::request::Parts;
use reqwest::Method;
use rmcp::model::CallToolResult;

use crate::mcp::{
    AppState, create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
    custom_tools::workspaces_client::call_auth_service,
};

/// Lists the caller's Workspaces from Auth Service.
///
/// The verified token carries `workspace_ids`, but those claims are minted at
/// login and go stale the moment a Workspace is created or archived through any
/// surface. Reading from the authority keeps the gateway consistent with the web
/// application, which the dogfooding epic requires.
pub(crate) async fn call(state: &AppState, parts: &Parts) -> CallToolResult {
    match call_auth_service(state, parts, Method::GET, "/v1/workspaces", None).await {
        Ok(workspaces) => create_successful_mcp_tool_call_result(workspaces),
        Err(failure) => failure,
    }
}
