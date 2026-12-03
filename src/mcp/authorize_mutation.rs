use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

#[derive(Debug, Serialize)]
pub(super) struct AuthorizationRequest {
    pub action: &'static str,
    pub resource: AuthorizationResource,
}

#[derive(Debug, Serialize)]
pub(super) struct AuthorizationResource {
    pub resource_type: String,
    pub resource_id: String,
    pub workspace_id: String,
}

#[derive(Deserialize)]
struct AuthorizationDecision {
    allow: bool,
}

/// Converts a generated mutation tool into the stable Auth Service ABAC input.
/// Registry remains the final enforcement point for the dispatched operation.
pub(super) fn authorization_request(
    tool: &AvailableMcpTool,
    workspace_id: &str,
) -> AuthorizationRequest {
    let resource_type = tool
        .name
        .split_once("__")
        .map_or_else(|| tool.name.clone(), |(service, _)| service.to_owned());
    AuthorizationRequest {
        action: action(&tool.method),
        resource: AuthorizationResource {
            resource_type,
            resource_id: tool.name.clone(),
            workspace_id: workspace_id.to_owned(),
        },
    }
}

pub(super) async fn authorize(
    client: &reqwest::Client,
    auth_service_url: &str,
    auth_service_api_key: &str,
    bearer_token: &http::HeaderValue,
    request: &AuthorizationRequest,
) -> Result<bool, ()> {
    let response = client
        .post(format!(
            "{}/v1/authorize",
            auth_service_url.trim_end_matches('/')
        ))
        .header("x-auth-service-key", auth_service_api_key)
        .header(http::header::AUTHORIZATION, bearer_token)
        .json(request)
        .send()
        .await
        .map_err(|_| ())?;
    if !response.status().is_success() {
        return Err(());
    }
    response
        .json::<AuthorizationDecision>()
        .await
        .map(|decision| decision.allow)
        .map_err(|_| ())
}

fn action(method: &Method) -> &'static str {
    match *method {
        Method::DELETE => "delete",
        Method::PUT | Method::PATCH => "edit",
        _ => "write",
    }
}
