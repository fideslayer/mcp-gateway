use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{CallToolRequestParams, CallToolResponse},
    service::RequestContext,
};
use serde_json::Value;

use crate::mcp::{
    McpGateway,
    custom_tools::{list_workspaces_service, list_workspaces_tool},
    select_available_mcp_tool::requested_available_mcp_tool,
};

pub(super) async fn call_tool(
    gateway: &McpGateway,
    request: CallToolRequestParams,
    context: RequestContext<RoleServer>,
) -> Result<CallToolResponse, McpError> {
    let parts = context
        .extensions
        .get::<Parts>()
        .ok_or_else(|| McpError::internal_error("HTTP request context missing", None))?;
    if request.name == list_workspaces_tool::NAME {
        let principal = gateway.authenticated_mcp_principal(parts)?;
        return Ok(list_workspaces_service::call(principal).into());
    }
    let can_write = gateway
        .authenticated_mcp_principal(parts)?
        .can_write(&gateway.state.config.write_scope);
    let tool =
        requested_available_mcp_tool(&gateway.state.catalog, &request.name, can_write)?.clone();
    gateway
        .call_owning_service(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
}
