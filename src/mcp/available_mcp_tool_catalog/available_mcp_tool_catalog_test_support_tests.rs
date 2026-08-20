use std::sync::Arc;

use reqwest::Method;
use rmcp::model::Tool;
use serde_json::Map;

use super::AvailableMcpTool;

pub(crate) fn read_only_available_mcp_tool(base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__read".into(),
        method: Method::GET,
        path: "/items".into(),
        base_url,
        read_only: true,
        requires_workspace_selection: true,
        tool: Tool::new("test__read", "test fixture", Arc::new(Map::new())),
    }
}

pub(crate) fn unscoped_read_only_available_mcp_tool(base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__workspace_discovery".into(),
        method: Method::GET,
        path: "/workspaces".into(),
        base_url,
        read_only: true,
        requires_workspace_selection: false,
        tool: Tool::new(
            "test__workspace_discovery",
            "test fixture",
            Arc::new(Map::new()),
        ),
    }
}

pub(crate) fn mutating_available_mcp_tool(base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__write".into(),
        method: Method::POST,
        path: "/items".into(),
        base_url,
        read_only: false,
        requires_workspace_selection: true,
        tool: Tool::new("test__write", "test fixture", Arc::new(Map::new())),
    }
}
