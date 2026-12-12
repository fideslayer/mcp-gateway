//! Registry's legacy nested MCP descriptors, compiled from the pinned Registry rather than copied.
// The registry submodule is formatted by its own repository; do not reformat it here.
#[rustfmt::skip]
#[path = "../../../openapi/contracts/registry/src/modules/api/routes/mcp/mcp.tool.rs"]
mod legacy_tool;
use legacy_tool::McpTool;
#[rustfmt::skip]
#[path = "../../../openapi/contracts/registry/src/modules/api/routes/mcp/mcp.tool_catalog.rs"]
mod legacy_catalog;
#[rustfmt::skip]
#[path = "../../../openapi/contracts/registry/src/modules/api/routes/mcp/mcp.tool_contracts.rs"]
mod legacy_contracts;

/// Registry source files the legacy descriptors come from; hashed into the export's provenance.
pub(super) const SOURCES: [&str; 3] = [
    "mcp.tool.rs",
    "mcp.tool_catalog.rs",
    "mcp.tool_contracts.rs",
];

pub(super) fn tools() -> Vec<McpTool> {
    legacy_catalog::READONLY_TOOLS
        .iter()
        .chain(legacy_catalog::MUTATING_TOOLS)
        .map(|(name, description, mutating)| {
            let tool = legacy_contracts::mcp_tool_contract(name, description, *mutating);
            let _is_mutating = tool.mutating;
            tool
        })
        .collect()
}
