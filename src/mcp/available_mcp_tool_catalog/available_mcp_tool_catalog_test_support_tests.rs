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
        proxies_caller_bearer: false,
        tool: Tool::new("test__read", "test fixture", Arc::new(Map::new())),
    }
}

pub(crate) fn workspace_query_tool(base_url: String) -> AvailableMcpTool {
    let input_schema = serde_json::json!({
        "type": "object",
        "properties": {
            "query": {
                "type": "object",
                "properties": { "workspace_id": { "type": "string" } }
            }
        }
    });
    AvailableMcpTool {
        name: "test__systems".into(),
        method: Method::GET,
        path: "/api/v1/systems".into(),
        base_url,
        read_only: true,
        requires_workspace_selection: true,
        proxies_caller_bearer: false,
        tool: Tool::new(
            "test__systems",
            "test fixture",
            Arc::new(input_schema.as_object().unwrap().clone()),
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
        proxies_caller_bearer: false,
        tool: Tool::new("test__write", "test fixture", Arc::new(Map::new())),
    }
}
pub(crate) fn bodyless_available_mcp_tool(method: Method, base_url: String) -> AvailableMcpTool {
    AvailableMcpTool {
        name: "test__bodyless".into(),
        method,
        path: "/items".into(),
        base_url,
        read_only: true,
        requires_workspace_selection: false,
        proxies_caller_bearer: false,
        tool: Tool::new("test__bodyless", "test fixture", Arc::new(Map::new())),
    }
}
pub(crate) fn workspace_path_tool(base_url: String) -> AvailableMcpTool {
    let input_schema = serde_json::json!({
        "type": "object",
        "properties": {
            "path": {
                "type": "object",
                "properties": { "workspace_id": { "type": "string" } },
                "required": ["workspace_id"]
            }
        },
        "required": ["path"]
    });
    AvailableMcpTool {
        name: "test__export".into(),
        method: Method::GET,
        path: "/api/v1/workspaces/{workspace_id}/export".into(),
        base_url,
        read_only: true,
        requires_workspace_selection: true,
        proxies_caller_bearer: false,
        tool: Tool::new(
            "test__export",
            "test fixture",
            Arc::new(input_schema.as_object().unwrap().clone()),
        ),
    }
}
