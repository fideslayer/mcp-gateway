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
use serde_json::{Map, Value, json};

use super::{
    AppState,
    available_mcp_tool_catalog::AvailableMcpTool,
    list_available_mcp_tools::{find_available_mcp_tool, list_available_mcp_tools},
};

const LIST_WORKSPACES_TOOL: &str = "fideslayer_list_workspaces";

fn list_workspaces_tool() -> Tool {
    Tool::new(
        LIST_WORKSPACES_TOOL,
        "List workspace IDs authorized for this user. Send the selected ID as x-fideslayer-workspace-id on subsequent tool calls.",
        Arc::new(Map::new()),
    )
}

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
        let mut tools =
            list_available_mcp_tools(&self.state.catalog, self.state.config.allow_mutations);
        tools.push(list_workspaces_tool());
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        if name == LIST_WORKSPACES_TOOL {
            Some(list_workspaces_tool())
        } else {
            find_available_mcp_tool(&self.state.catalog, name, self.state.config.allow_mutations)
                .map(AvailableMcpTool::tool)
        }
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
        if request.name == LIST_WORKSPACES_TOOL {
            let principal = self.authenticated_mcp_principal(parts)?;
            return Ok(
                crate::mcp::create_mcp_tool_call_result::create_successful_mcp_tool_call_result(
                    json!({ "workspace_ids": principal.workspace_ids }),
                )
                .into(),
            );
        }
        let tool = self.requested_available_mcp_tool(&request.name)?.clone();
        self.call_owning_service(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
    }
}
