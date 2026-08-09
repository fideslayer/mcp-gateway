use std::sync::Arc;

use reqwest::Method;
use rmcp::model::Tool;
use serde_json::Map;

use super::CatalogTool;

pub(crate) fn read_only_tool(base_url: String) -> CatalogTool {
    CatalogTool {
        name: "test__read".into(),
        method: Method::GET,
        path: "/items".into(),
        base_url,
        read_only: true,
        tool: Tool::new("test__read", "test fixture", Arc::new(Map::new())),
    }
}
