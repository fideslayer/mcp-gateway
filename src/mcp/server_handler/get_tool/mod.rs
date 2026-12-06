use rmcp::model::Tool;

use crate::mcp::{
    McpGateway, custom_tools::list_workspaces_tool, select_available_mcp_tool::available_mcp_tool,
};

pub(super) fn get_tool(gateway: &McpGateway, name: &str) -> Option<Tool> {
    if name == list_workspaces_tool::NAME {
        Some(list_workspaces_tool::tool())
    } else {
        available_mcp_tool(&gateway.state.catalog, name)
    }
}
