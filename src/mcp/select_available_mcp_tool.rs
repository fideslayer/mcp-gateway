use rmcp::{
    ErrorData as McpError,
    model::{ErrorCode, Tool},
};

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
    find_available_mcp_tool(catalog, name, can_write).ok_or_else(|| {
        McpError::new(
            ErrorCode::METHOD_NOT_FOUND,
            unknown_tool_message(name),
            None,
        )
    })
}

/// Same text for unknown and hidden tools, so a read-only caller learns nothing new.
fn unknown_tool_message(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        .take(64)
        .collect();
    // Quote only a name that matched the raw input; a cleaned or cut name is not what the caller sent.
    let subject = if cleaned.is_empty() || cleaned != name {
        "the requested tool".to_string()
    } else {
        format!("'{cleaned}'")
    };
    format!("Tool not found: {subject}. Use tools/list to list the tools.")
}

pub(super) fn available_mcp_tool(catalog: &AvailableMcpToolCatalog, name: &str) -> Option<Tool> {
    find_available_mcp_tool(catalog, name, false).map(AvailableMcpTool::tool)
}
