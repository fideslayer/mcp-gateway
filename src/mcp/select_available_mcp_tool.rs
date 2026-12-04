use rmcp::{ErrorData as McpError, model::Tool};

use super::{
    available_mcp_tool_catalog::{AvailableMcpTool, AvailableMcpToolCatalog},
    list_available_mcp_tools::find_available_mcp_tool,
};

#[cfg(test)]
#[path = "select_available_mcp_tool_tests.rs"]
mod select_available_mcp_tool_tests;

pub(super) fn requested_available_mcp_tool<'a>(
    catalog: &'a AvailableMcpToolCatalog,
    name: &str,
    can_write: bool,
) -> Result<&'a AvailableMcpTool, McpError> {
    find_available_mcp_tool(catalog, name, can_write)
        .ok_or_else(McpError::method_not_found::<rmcp::model::CallToolRequestMethod>)
}

pub(super) fn available_mcp_tool(catalog: &AvailableMcpToolCatalog, name: &str) -> Option<Tool> {
    find_available_mcp_tool(catalog, name, false).map(AvailableMcpTool::tool)
}
