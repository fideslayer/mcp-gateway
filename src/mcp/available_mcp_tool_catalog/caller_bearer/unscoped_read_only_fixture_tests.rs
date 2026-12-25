use std::sync::Arc;

use reqwest::Method;
use rmcp::model::Tool;
use serde_json::Map;

use crate::mcp::available_mcp_tool_catalog::AvailableMcpTool;

pub(crate) fn unscoped_read_only_available_mcp_tool(base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__workspace_discovery".into(),
        method: Method::GET,
        path: "/workspaces".into(),
        base_url,
        read_only: true,
        json_statuses: vec![200],
        requires_workspace_selection: false,
        proxies_caller_bearer: false,
        tool: Tool::new(
            "test__workspace_discovery",
            "test fixture",
            Arc::new(Map::new()),
        ),
    }
}
