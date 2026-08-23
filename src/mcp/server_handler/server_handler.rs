mod call_tool;
mod get_info;
mod get_tool;
mod list_tools;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, ListToolsResult, PaginatedRequestParams,
        ServerInfo, Tool,
    },
    service::RequestContext,
};

use super::McpGateway;

impl ServerHandler for McpGateway {
    fn get_info(&self) -> ServerInfo {
        get_info::get_info()
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        list_tools::list_tools(self, request, context)
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        get_tool::get_tool(self, name)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        call_tool::call_tool(self, request, context).await
    }
}
