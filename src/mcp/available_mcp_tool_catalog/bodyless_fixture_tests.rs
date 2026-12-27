use std::sync::Arc;

use reqwest::Method;
use rmcp::model::Tool;
use serde_json::Map;

use super::AvailableMcpTool;

pub(crate) fn bodyless_available_mcp_tool(method: Method, base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__bodyless".into(),
        method,
        path: "/items".into(),
        base_url,
        read_only: true,
        json_statuses: vec![200],
        requires_workspace_selection: false,
        proxies_caller_bearer: false,
        tool: Tool::new("test__bodyless", "test fixture", Arc::new(Map::new())),
    }
}
