use std::sync::Arc;

use reqwest::Method;
use rmcp::model::Tool;

use super::AvailableMcpTool;

/// Mirrors the real generated `registry__list_runs` schema: an optional
/// `system_id`/`flow_id` query group, with no `workspace_id` in that group.
pub(crate) fn list_runs_query_tool(base_url: String) -> AvailableMcpTool {
    let input_schema = serde_json::json!({
        "type": "object",
        "properties": {
            "query": {
                "type": "object",
                "properties": {
                    "system_id": { "type": "string" },
                    "flow_id": { "type": "string" }
                }
            }
        }
    });
    AvailableMcpTool {
        name: "test__list_runs".into(),
        method: Method::GET,
        path: "/api/v1/runs".into(),
        base_url,
        read_only: true,
        json_statuses: vec![200],
        requires_workspace_selection: true,
        proxies_caller_bearer: false,
        tool: Tool::new(
            "test__list_runs",
            "test fixture",
            Arc::new(input_schema.as_object().unwrap().clone()),
        ),
    }
}
