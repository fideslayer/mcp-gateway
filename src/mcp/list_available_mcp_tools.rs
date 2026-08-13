use rmcp::model::Tool;

use super::available_mcp_tool_catalog::{AvailableMcpTool, AvailableMcpToolCatalog};

pub(crate) fn find_available_mcp_tool<'a>(
    catalog: &'a AvailableMcpToolCatalog,
    name: &str,
    can_write: bool,
) -> Option<&'a AvailableMcpTool> {
    catalog.find_available_tool(can_write, name)
}

pub(crate) fn list_available_mcp_tools(
    catalog: &AvailableMcpToolCatalog,
    can_write: bool,
) -> Vec<Tool> {
    catalog.list_available_tools(can_write)
}
