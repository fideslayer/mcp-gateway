use rmcp::{ErrorData as McpError, model::Tool};

use super::{
    available_mcp_tool_catalog::{AvailableMcpTool, AvailableMcpToolCatalog},
    list_available_mcp_tools::find_available_mcp_tool,
};

pub(super) fn requested_available_mcp_tool<'a>(
    catalog: &'a AvailableMcpToolCatalog,
    name: &str,
    allow_mutations: bool,
    can_write: bool,
) -> Result<&'a AvailableMcpTool, McpError> {
    find_available_mcp_tool(catalog, name, allow_mutations, can_write)
        .ok_or_else(McpError::method_not_found::<rmcp::model::CallToolRequestMethod>)
}

pub(super) fn available_mcp_tool(
    catalog: &AvailableMcpToolCatalog,
    name: &str,
    allow_mutations: bool,
) -> Option<Tool> {
    find_available_mcp_tool(catalog, name, allow_mutations, false).map(AvailableMcpTool::tool)
}
