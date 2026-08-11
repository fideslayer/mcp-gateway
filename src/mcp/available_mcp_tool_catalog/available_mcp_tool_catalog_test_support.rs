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
        tool: Tool::new("test__read", "test fixture", Arc::new(Map::new())),
    }
}
