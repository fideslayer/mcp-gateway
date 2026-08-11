use rmcp::model::Tool;

use super::available_mcp_tool_catalog::{AvailableMcpTool, AvailableMcpToolCatalog};

pub(crate) fn find_available_mcp_tool<'a>(
    catalog: &'a AvailableMcpToolCatalog,
    name: &str,
    allow_mutations: bool,
) -> Option<&'a AvailableMcpTool> {
    catalog.find_available_tool(name, allow_mutations)
}

pub(crate) fn list_available_mcp_tools(
    catalog: &AvailableMcpToolCatalog,
    allow_mutations: bool,
) -> Vec<Tool> {
    catalog.list_available_tools(allow_mutations)
}
