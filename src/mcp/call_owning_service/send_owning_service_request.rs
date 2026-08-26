use http::{HeaderMap, request::Parts};
use rmcp::{ErrorData as McpError, model::CallToolResult};
use serde_json::Value;

use crate::mcp::{
    McpGateway,
    authorize_mutation::{authorization_request, authorize},
    available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
};

use super::{
    build_owning_service_request::{endpoint, query},
    create_discovery_catalog_result::create_discovery_catalog_result,
    create_service_identity_assertion::ServiceIdentityAssertion,
    map_owning_service_failure_to_mcp_error::{
        owning_service_could_not_be_reached, owning_service_rejected_request,
        signed_service_identity_headers_could_not_be_created,
    },
    pin_selected_workspace::pin_selected_workspace,
    require_write_scope::missing_write_eligibility,
    selected_workspace::selected_workspace_id,
};

impl McpGateway {
    pub(crate) async fn call_owning_service(
        &self,
        tool: &AvailableMcpTool,
        arguments: Value,
        parts: &Parts,
    ) -> Result<CallToolResult, McpError> {
        let principal = self.authenticated_mcp_principal(parts)?;
        let mut arguments = arguments.as_object().cloned().unwrap_or_default();
        let selected_workspace = if tool.requires_workspace_selection {
            let workspace_id = selected_workspace_id(&arguments, principal)?;
            arguments.remove("workspace_id");
            Some(workspace_id)
        } else {
            None
        };
        if let Some(workspace_id) = selected_workspace.as_deref() {
            pin_selected_workspace(tool, &mut arguments, workspace_id)?;
        }
        let service_identity_headers = if let Some(workspace_id) = selected_workspace.as_deref() {
            ServiceIdentityAssertion::new(
                &self.state.config.downstream_context_secret,
                &principal.subject,
                workspace_id,
            )
            .and_then(|assertion| assertion.signed_headers())
            .map_err(signed_service_identity_headers_could_not_be_created)?
        } else {
            HeaderMap::new()
        };
        if !principal
            .scopes
            .iter()
            .any(|scope| scope == &self.state.config.required_scope)
        {
            return Ok(
                crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result(
                    "Required scope missing",
                ),
            );
        }
        if let Some(result) =
            missing_write_eligibility(tool, principal, &self.state.config.write_scope)
        {
            return Ok(result);
        }

        if !tool.read_only && self.state.config.enable_mutation_authorization {
            let Some(workspace_id) = selected_workspace.as_deref() else {
                return Ok(
                    crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result(
                        "Workspace selection required",
                    ),
                );
            };
            let Some(bearer_token) = parts.headers.get(http::header::AUTHORIZATION) else {
                return Ok(
                    crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result(
                        "Authentication context missing",
                    ),
                );
            };
            let allowed = authorize(
                &self.state.client,
                &self.state.config.auth_service_url,
                &self.state.config.auth_service_api_key,
                bearer_token,
                &authorization_request(tool, workspace_id),
            )
            .await;
            if !matches!(allowed, Ok(true)) {
                return Ok(
                    crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result(
                        "Mutation authorization denied",
                    ),
                );
            }
        }

        let mut trace_headers = HeaderMap::new();
        crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
        let request = self
            .state
            .client
            .request(tool.method.clone(), endpoint(tool, &arguments)?)
            .header("x-mcp-api-key", &self.state.config.downstream_api_key)
            .headers(service_identity_headers)
            .headers(trace_headers)
            .query(&query(&arguments));
        let response = match arguments.get("body") {
            Some(body) => request.json(body),
            None => request,
        }
        .send()
        .await
        .map_err(|error| owning_service_could_not_be_reached(tool, error))?;
        let status = response.status();
        let response_headers = response.headers().clone();
        let body = response.json::<Value>().await.unwrap_or(Value::Null);
        if !status.is_success() {
            return Ok(owning_service_rejected_request(tool, status, &body));
        }
        let body = create_discovery_catalog_result(&tool.name, &response_headers, body);
        Ok(create_successful_mcp_tool_call_result(body))
    }
}
