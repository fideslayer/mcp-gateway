use std::sync::Arc;

use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{
        CacheScope, CallToolRequestParams, CallToolResponse, ListToolsResult,
        PaginatedRequestParams, ServerCapabilities, ServerInfo, Tool,
    },
    service::RequestContext,
};
use serde_json::Value;

use super::{
    AppState,
    can_principal_write::can_principal_write,
    custom_tools::{list_workspaces_service, list_workspaces_tool},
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
        tools.push(list_workspaces_tool::tool());
        Ok(ListToolsResult {
            tools,
            // SEP-2549: clients negotiating protocol >= 2026-07-28 require cache
            // directives on list results and reject the response without them.
            // The catalog is per-principal (scope-gated), so it is private and
            // never cached across callers.
            ttl_ms: Some(0),
            cache_scope: Some(CacheScope::Private),
            ..Default::default()
        })
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        if name == list_workspaces_tool::NAME {
            Some(list_workspaces_tool::tool())
        } else {
            available_mcp_tool(&self.state.catalog, name)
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
        if request.name == list_workspaces_tool::NAME {
            let principal = self.authenticated_mcp_principal(parts)?;
            return Ok(list_workspaces_service::call(principal).into());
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

#[cfg(test)]
#[path = "handle_mcp_tool_call_tests.rs"]
mod handle_mcp_tool_call_tests;
