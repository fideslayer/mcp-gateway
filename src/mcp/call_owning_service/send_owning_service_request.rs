use http::{HeaderMap, request::Parts};
use rmcp::{ErrorData as McpError, model::CallToolResult};
use serde_json::Value;

use crate::mcp::{
    McpGateway, available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
};

use super::{
    build_owning_service_request::{endpoint, query},
    create_service_identity_assertion::ServiceIdentityAssertion,
    map_owning_service_failure_to_mcp_error::{
        owning_service_could_not_be_reached, owning_service_rejected_request,
        signed_service_identity_headers_could_not_be_created,
    },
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
        let workspace_id = principal.workspace_id.as_deref().ok_or_else(|| {
            McpError::invalid_params(
                "Workspace selection required; call fideslayer_list_workspaces and send x-fideslayer-workspace-id on subsequent tool calls",
                None,
            )
        })?;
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
        if let Some(result) = selected_workspace_id(tool, principal) {
            return Ok(result);
        }
        if !self.state.config.allow_mutations && !tool.read_only {
            return Ok(
                crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result(
                    "Tool not available",
                ),
            );
        }
        if let Some(result) =
            missing_write_eligibility(tool, principal, &self.state.config.write_scope)
        {
            return Ok(result);
        }
        let service_identity_headers = ServiceIdentityAssertion::new(
            &self.state.config.downstream_context_secret,
            &principal.subject,
            workspace_id,
        )
        .and_then(|assertion| assertion.signed_headers())
        .map_err(signed_service_identity_headers_could_not_be_created)?;
        let arguments = arguments.as_object().cloned().unwrap_or_default();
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
        let body = response.json::<Value>().await.unwrap_or(Value::Null);
        if !status.is_success() {
            return Ok(owning_service_rejected_request(tool, status));
        }
        Ok(create_successful_mcp_tool_call_result(body))
    }

    pub(crate) fn authenticated_mcp_principal<'a>(
        &'a self,
        parts: &'a Parts,
    ) -> Result<&'a crate::auth::AuthenticatedMcpPrincipal, McpError> {
        parts
            .extensions
            .get::<crate::auth::AuthenticatedMcpPrincipal>()
            .ok_or_else(|| McpError::internal_error("Authentication context missing", None))
    }
}
