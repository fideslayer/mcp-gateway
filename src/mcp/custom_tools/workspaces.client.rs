use http::request::Parts;
use reqwest::Method;
use rmcp::model::CallToolResult;
use serde_json::Value;

use crate::mcp::{AppState, create_mcp_tool_call_result::create_failed_mcp_tool_call_result};

/// Calls Auth Service, the canonical Workspace authority, on behalf of the caller.
///
/// The caller bearer token is forwarded so Auth Service makes the authorization
/// decision, exactly as it does for the browser; the shared service key stays
/// inside the gateway.
pub(crate) async fn call_auth_service(
    state: &AppState,
    parts: &Parts,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> Result<Value, CallToolResult> {
    let authorization = parts
        .headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| create_failed_mcp_tool_call_result("Missing bearer token"))?;
    let mut trace_headers = http::HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    let request = state
        .client
        .request(
            method,
            format!(
                "{}{path}",
                state.config.auth_service_url.trim_end_matches('/')
            ),
        )
        .header("authorization", authorization)
        .header("x-auth-service-key", &state.config.auth_service_api_key)
        .headers(trace_headers);
    let response = match body {
        Some(body) => request.json(&body).send().await,
        None => request.send().await,
    }
    .map_err(|_| create_failed_mcp_tool_call_result("Auth Service unavailable"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(create_failed_mcp_tool_call_result(failure_message(
            status,
            response.text().await.unwrap_or_default(),
        )));
    }
    response
        .json::<Value>()
        .await
        .map_err(|_| create_failed_mcp_tool_call_result("Auth Service returned an unreadable body"))
}

/// Describes an Auth Service rejection without leaking internal details.
fn failure_message(status: reqwest::StatusCode, detail: String) -> String {
    let reason = match status {
        reqwest::StatusCode::UNAUTHORIZED => "Not authenticated for this Workspace",
        reqwest::StatusCode::FORBIDDEN => "Not authorized for this Workspace",
        reqwest::StatusCode::NOT_FOUND => "Workspace not found",
        reqwest::StatusCode::CONFLICT => "Workspace change refused",
        _ => "Workspace request failed",
    };
    let detail = detail.trim();
    if detail.is_empty() {
        reason.to_string()
    } else {
        format!("{reason}: {detail}")
    }
}
