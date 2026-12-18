mod call_tool;
mod get_info;
mod get_tool;
pub(crate) mod list_tools;

#[cfg(test)]
mod initialize_test_support;
#[cfg(test)]
mod initialize_tests;

use std::borrow::Cow;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, ListToolsResult, PaginatedRequestParams,
        ProtocolVersion, ServerConfig, Tool,
    },
    service::RequestContext,
};

use super::McpGateway;

impl ServerHandler for McpGateway {
    fn get_info(&self) -> ServerConfig {
        get_info::get_info()
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        // The 2025 versions keep `initialize` working for Claude Code and claude.ai connectors.
        // The 2025 versions keep `initialize` working for Claude Code and claude.ai connectors.
        Cow::Borrowed(&[
            ProtocolVersion::V_2025_06_18,
            ProtocolVersion::V_2025_11_25,
            ProtocolVersion::V_2026_07_28,
        ])
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        list_tools::list_tools(self, request, &context)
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
