mod add_workspace_selection;
mod generated_mcp_tool_catalog_load_error;
mod generated_mcp_tool_catalog_schema;
mod load_available_mcp_tools_from_generated_catalog;

pub(crate) use add_workspace_selection::group_contains_workspace_id;
pub use generated_mcp_tool_catalog_load_error::GeneratedMcpToolCatalogLoadError;
pub use load_available_mcp_tools_from_generated_catalog::{
    AvailableMcpTool, AvailableMcpToolCatalog,
};

#[cfg(test)]
#[path = "available_mcp_tool_catalog_test_support_tests.rs"]
pub(crate) mod available_mcp_tool_catalog_test_support;
#[cfg(test)]
mod available_mcp_tool_catalog_tests;
#[cfg(test)]
mod workspace_transfer_tests;
