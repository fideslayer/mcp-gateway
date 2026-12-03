use std::sync::Arc;

use rmcp::model::Tool;
use serde_json::{Map, json};

pub(crate) const NAME: &str = "fideslayer_list_workspaces";

pub(crate) fn tool() -> Tool {
    Tool::new(
        NAME,
        "List workspace IDs authorized for this user. Pass a selected ID as workspace_id in subsequent tool calls.",
        Arc::new(Map::from_iter([("type".into(), json!("object"))])),
    )
    .with_annotations(rmcp::model::ToolAnnotations::new().read_only(true))
}
