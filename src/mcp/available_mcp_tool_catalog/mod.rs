mod add_workspace_selection;
pub(crate) mod caller_bearer;
mod generated_mcp_tool_catalog_load_error;
mod generated_mcp_tool_catalog_schema;
mod load_available_mcp_tools_from_generated_catalog;
mod requires_workspace_selection;
mod workspace_parameter;

pub use generated_mcp_tool_catalog_load_error::GeneratedMcpToolCatalogLoadError;
pub use load_available_mcp_tools_from_generated_catalog::{
    AvailableMcpTool, AvailableMcpToolCatalog,
};
pub(crate) use workspace_parameter::group_contains_workspace_id;

#[cfg(test)]
#[path = "available_mcp_tool_catalog_test_support_tests.rs"]
pub(crate) mod available_mcp_tool_catalog_test_support;
#[cfg(test)]
mod available_mcp_tool_catalog_tests;
#[cfg(test)]
#[cfg(test)]
pub(crate) mod bodyless_fixture_tests;
#[cfg(test)]
mod contract_json_reply_tests;
#[cfg(test)]
mod horizontal_flow_tests;
#[cfg(test)]
#[path = "list_runs_query_fixture_tests.rs"]
pub(crate) mod list_runs_query_fixture;
#[cfg(test)]
mod list_runs_query_schema_tests;
#[cfg(test)]
mod not_applicable_tool_tests;
#[cfg(test)]
mod requires_workspace_selection_tests;
#[cfg(test)]
mod run_order_description_tests;
#[cfg(test)]
mod workspace_transfer_tests;
