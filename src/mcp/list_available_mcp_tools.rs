use rmcp::model::Tool;

use super::catalog::{CatalogTool, ToolCatalog};

pub(crate) fn find_available_mcp_tool<'a>(
    catalog: &'a ToolCatalog,
    name: &str,
    allow_mutations: bool,
) -> Option<&'a CatalogTool> {
    catalog.get(name, allow_mutations)
}

pub(crate) fn list_available_mcp_tools(catalog: &ToolCatalog, allow_mutations: bool) -> Vec<Tool> {
    catalog.list(allow_mutations)
}
