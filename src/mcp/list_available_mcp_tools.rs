use rmcp::model::Tool;

use super::available_mcp_tool_catalog::{AvailableMcpTool, AvailableMcpToolCatalog};

pub(crate) fn find_available_mcp_tool<'a>(
    catalog: &'a AvailableMcpToolCatalog,
    name: &str,
    allow_mutations: bool,
    can_write: bool,
) -> Option<&'a AvailableMcpTool> {
    catalog.find_available_tool(name, allow_mutations, can_write)
}

pub(crate) fn list_available_mcp_tools(
    catalog: &AvailableMcpToolCatalog,
    allow_mutations: bool,
    can_write: bool,
) -> Vec<Tool> {
    catalog.list_available_tools(allow_mutations, can_write)
}
