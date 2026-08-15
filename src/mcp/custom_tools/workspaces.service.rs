use http::request::Parts;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::Method;
use rmcp::model::CallToolResult;
use serde_json::{Map, Value};

use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{
        AppState,
        create_mcp_tool_call_result::{
            create_failed_mcp_tool_call_result, create_successful_mcp_tool_call_result,
        },
        custom_tools::{workspaces_client::call_auth_service, workspaces_tools},
    },
};

/// Returns true when the named tool is one of the Workspace CRUD tools.
pub(crate) fn handles(name: &str) -> bool {
    matches!(
        name,
        workspaces_tools::GET_NAME
            | workspaces_tools::CREATE_NAME
            | workspaces_tools::UPDATE_NAME
            | workspaces_tools::ARCHIVE_NAME
    )
}

/// Executes a Workspace CRUD tool against Auth Service.
pub(crate) async fn call(
    state: &AppState,
    parts: &Parts,
    principal: &AuthenticatedMcpPrincipal,
    name: &str,
    arguments: &Map<String, Value>,
) -> CallToolResult {
    if name != workspaces_tools::GET_NAME && !principal.can_write(&state.config.write_scope) {
        return create_failed_mcp_tool_call_result("Effective write capability missing");
    }
    let request = match build_request(name, arguments) {
        Ok(request) => request,
        Err(failure) => return failure,
    };
    match call_auth_service(state, parts, request.0, &request.1, request.2).await {
        Ok(workspace) => create_successful_mcp_tool_call_result(workspace),
        Err(failure) => failure,
    }
}

/// Maps a tool call onto the Auth Service method, path, and body it proxies to.
fn build_request(
    name: &str,
    arguments: &Map<String, Value>,
) -> Result<(Method, String, Option<Value>), CallToolResult> {
    match name {
        workspaces_tools::GET_NAME => Ok((Method::GET, workspace_path(arguments)?, None)),
        workspaces_tools::CREATE_NAME => Ok((
            Method::POST,
            "/v1/workspaces".to_string(),
            Some(serde_json::json!({ "name": string_argument(arguments, "name")? })),
        )),
        workspaces_tools::UPDATE_NAME => Ok((
            Method::PATCH,
            workspace_path(arguments)?,
            Some(serde_json::json!({ "name": string_argument(arguments, "name")? })),
        )),
        workspaces_tools::ARCHIVE_NAME => Ok((
            Method::POST,
            format!("{}/archive", workspace_path(arguments)?),
            None,
        )),
        _ => Err(create_failed_mcp_tool_call_result("Unknown Workspace tool")),
    }
}

fn workspace_path(arguments: &Map<String, Value>) -> Result<String, CallToolResult> {
    let workspace_id = string_argument(arguments, "workspace_id")?;
    Ok(format!(
        "/v1/workspaces/{}",
        utf8_percent_encode(&workspace_id, NON_ALPHANUMERIC)
    ))
}

fn string_argument(arguments: &Map<String, Value>, key: &str) -> Result<String, CallToolResult> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
        .ok_or_else(|| create_failed_mcp_tool_call_result(format!("{key} is required")))
}
