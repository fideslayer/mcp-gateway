use std::sync::Arc;

use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, ListToolsResult, PaginatedRequestParams,
        ServerCapabilities, ServerInfo, Tool,
    },
    service::RequestContext,
};
use serde_json::Value;

use super::{
    AppState,
    can_principal_write::can_principal_write,
    custom_tools::custom_tool_dispatch::{
        call_custom_tool, custom_tools, find_custom_tool, is_custom_tool,
    },
    list_available_mcp_tools::list_available_mcp_tools,
    select_available_mcp_tool::{available_mcp_tool, requested_available_mcp_tool},
};

#[derive(Clone)]
pub struct McpGateway {
    pub(crate) state: Arc<AppState>,
}

impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }
}

impl ServerHandler for McpGateway {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let can_write = can_principal_write(
            context.extensions.get::<Parts>(),
            &self.state.config.write_scope,
        );
        let mut tools = list_available_mcp_tools(&self.state.catalog, can_write);
        tools.extend(custom_tools(can_write));
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        find_custom_tool(name).or_else(|| available_mcp_tool(&self.state.catalog, name))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| McpError::internal_error("HTTP request context missing", None))?;
        if is_custom_tool(&request.name) {
            let principal = self.authenticated_mcp_principal(parts)?.clone();
            return Ok(call_custom_tool(&self.state, parts, &principal, request)
                .await
                .into());
        }
        let can_write = self
            .authenticated_mcp_principal(parts)?
            .can_write(&self.state.config.write_scope);
        let tool =
            requested_available_mcp_tool(&self.state.catalog, &request.name, can_write)?.clone();
        self.call_owning_service(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
    }
}
