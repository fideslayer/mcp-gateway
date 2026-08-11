use std::sync::Arc;

use rmcp::model::Tool;
use serde_json::Map;

pub(crate) const NAME: &str = "fideslayer_list_workspaces";

pub(crate) fn tool() -> Tool {
    Tool::new(
        NAME,
        "List workspace IDs authorized for this user. Send the selected ID as x-fideslayer-workspace-id on subsequent tool calls.",
        Arc::new(Map::new()),
    )
}
