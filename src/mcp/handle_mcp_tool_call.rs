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
    available_mcp_tool_catalog::AvailableMcpTool,
    list_available_mcp_tools::{find_available_mcp_tool, list_available_mcp_tools},
};

#[derive(Clone)]
pub struct McpGateway {
    pub(crate) state: Arc<AppState>,
}

impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    fn requested_available_mcp_tool(&self, name: &str) -> Result<&AvailableMcpTool, McpError> {
        find_available_mcp_tool(&self.state.catalog, name, self.state.config.allow_mutations)
            .ok_or_else(McpError::method_not_found::<rmcp::model::CallToolRequestMethod>)
    }
}

impl ServerHandler for McpGateway {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        Ok(ListToolsResult {
            tools: list_available_mcp_tools(&self.state.catalog, self.state.config.allow_mutations),
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        find_available_mcp_tool(&self.state.catalog, name, self.state.config.allow_mutations)
            .map(AvailableMcpTool::tool)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool = self.requested_available_mcp_tool(&request.name)?.clone();
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| McpError::internal_error("HTTP request context missing", None))?;
        self.call_owning_service(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
    }
}
