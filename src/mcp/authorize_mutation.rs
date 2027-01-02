use reqwest::{Method, StatusCode};
use serde::{Deserialize, Serialize};

use crate::{
    auth_service_outage::{AUTH_SERVICE_TIMEOUT, AuthServiceOutage, trace_code},
    mcp::available_mcp_tool_catalog::AvailableMcpTool,
    trusted_http_client::transport_error_kind,
};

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

/// `Ok(false)` is a refusal: a 200 decision that does not allow, or the documented 401.
/// `Err` means Auth Service gave no usable answer, so the caller must fail closed.
pub(super) async fn authorize(
    client: &reqwest::Client,
    auth_service_url: &str,
    auth_service_api_key: &str,
    bearer_token: &http::HeaderValue,
    request: &AuthorizationRequest,
    span: &tracing::Span,
) -> Result<bool, AuthServiceOutage> {
    let url = format!("{}/v1/authorize", auth_service_url.trim_end_matches('/'));
    let call = span.in_scope(|| crate::gateway_observability::request(client, Method::POST, url));
    let response = call
        .timeout(AUTH_SERVICE_TIMEOUT)
        .header("x-auth-service-key", auth_service_api_key)
        .header(http::header::AUTHORIZATION, bearer_token)
        .json(request)
        .send()
        .await
        .map_err(|error| AuthServiceOutage::Transport(transport_error_kind(&error)))?;
    let status = response.status();
    if status == StatusCode::UNAUTHORIZED {
        // A denial for the caller, but an error for us: 401 can also mean a refused Gateway key.
        let trace_code = trace_code(span).map(tracing::field::display);
        tracing::error!(
            call = "authorize",
            status = status.as_u16(),
            trace_code,
            "auth service call failed"
        );
        return Ok(false);
    }
    if status != StatusCode::OK {
        return Err(AuthServiceOutage::Status(status.as_u16()));
    }
    response
        .json::<AuthorizationDecision>()
        .await
        .map(|decision| decision.allow)
        .map_err(|error| AuthServiceOutage::Unreadable(transport_error_kind(&error)))
}

fn action(method: &Method) -> &'static str {
    match *method {
        Method::DELETE => "delete",
        Method::PUT | Method::PATCH => "edit",
        _ => "write",
    }
}

#[cfg(test)]
#[path = "authorize_mutation_log_tests.rs"]
mod log_tests;
