use crate::mcp::{
    McpGateway, available_mcp_tool_catalog::AvailableMcpTool,
    create_mcp_tool_call_result::create_successful_mcp_tool_call_result,
};
use http::{Method, header::CONTENT_LENGTH, request::Parts};
use rmcp::model::CallToolResult;
use serde_json::Value;

use super::{
    authorize_tool_mutation::authorize_tool_mutation,
    build_owning_service_request::{endpoint, query},
    create_discovery_catalog_result::create_discovery_catalog_result,
    create_signed_service_identity_headers::signed_context_headers,
    log_refused_path_parameter::log_refused_path_parameter,
    map_owning_service_failure_to_tool_error::{
        owning_service_could_not_be_reached, owning_service_rejected_request,
        signed_service_identity_headers_could_not_be_created,
    },
    pin_selected_workspace::pin_selected_workspace,
    read_owning_service_body::read_owning_service_body,
    require_write_scope::{require_scope, require_write_eligibility},
    selected_workspace::selected_workspace_id,
    tool_error::ToolError,
    verified_bearer_headers::discovery_bearer_headers,
};

impl McpGateway {
    pub(crate) async fn call_owning_service(
        &self,
        tool: &AvailableMcpTool,
        arguments: Value,
        parts: &Parts,
    ) -> Result<CallToolResult, ToolError> {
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
        let service_identity_headers = signed_context_headers(
            &self.state.config.downstream_context_secret,
            &principal.subject,
            selected_workspace.as_deref(),
            &parts.extensions,
        )
        .map_err(|error| signed_service_identity_headers_could_not_be_created(&error, parts))?;
        require_scope(principal, &self.state.config.required_scope)?;
        require_write_eligibility(tool, principal, &self.state.config.write_scope)?;
        authorize_tool_mutation(
            tool,
            selected_workspace.as_deref(),
            parts,
            &self.state.client,
            &self.state.config,
        )
        .await?;
        let url = endpoint(tool, &arguments)
            .map_err(|error| log_refused_path_parameter(tool, error, parts))?;
        let request =
            crate::gateway_observability::request(&self.state.client, tool.method.clone(), url)
                .header("x-mcp-api-key", &self.state.config.downstream_api_key)
                .headers(service_identity_headers)
                .headers(discovery_bearer_headers(tool, parts)?)
                .query(&query(&arguments));
        let response = match arguments.get("body") {
            Some(body) => request.json(body),
            // Google Frontend answers 411 to a body-less POST/PUT/PATCH without Content-Length.
            None if [Method::POST, Method::PUT, Method::PATCH].contains(&tool.method) => {
                request.header(CONTENT_LENGTH, "0")
            }
            None => request,
        }
        .send()
        .await
        // The URL can carry a signed query, so it never leaves this line.
        .map_err(|error| owning_service_could_not_be_reached(tool, &error.without_url(), parts))?;
        let status = response.status();
        let response_headers = response.headers().clone();
        let body = read_owning_service_body(response, tool, parts).await?;
        if !status.is_success() {
            return Err(owning_service_rejected_request(tool, status, &body, parts));
        }
        let body = create_discovery_catalog_result(&tool.name, &response_headers, body);
        Ok(create_successful_mcp_tool_call_result(&body))
    }
}
