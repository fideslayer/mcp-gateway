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

use super::{AppState, catalog::CatalogTool};

#[derive(Clone)]
pub struct McpGateway {
    pub(crate) state: Arc<AppState>,
}

impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    fn catalog_tool(&self, name: &str) -> Result<&CatalogTool, McpError> {
        self.state
            .catalog
            .get(name, self.state.config.allow_mutations)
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
            tools: self.state.catalog.list(self.state.config.allow_mutations),
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.state
            .catalog
            .get(name, self.state.config.allow_mutations)
            .map(CatalogTool::tool)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let tool = self.catalog_tool(&request.name)?.clone();
        let parts = context
            .extensions
            .get::<Parts>()
            .ok_or_else(|| McpError::internal_error("HTTP request context missing", None))?;
        self.proxy(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
    }
}
