use std::sync::Arc;

use rmcp::model::Tool;
use serde_json::{Map, Value, json};

pub(crate) const GET_NAME: &str = "fideslayer_get_workspace";
pub(crate) const CREATE_NAME: &str = "fideslayer_create_workspace";
pub(crate) const UPDATE_NAME: &str = "fideslayer_update_workspace";
pub(crate) const ARCHIVE_NAME: &str = "fideslayer_archive_workspace";

/// Returns the read-only Workspace tools every authenticated caller may use.
pub(crate) fn read_tools() -> Vec<Tool> {
    vec![Tool::new(
        GET_NAME,
        "Read a single Workspace by id.",
        schema(&["workspace_id"], json!({ "workspace_id": identifier() })),
    )]
}

/// Returns the Workspace tools that require an effective write capability.
pub(crate) fn write_tools() -> Vec<Tool> {
    vec![
        Tool::new(
            CREATE_NAME,
            "Create a Workspace owned by the calling user.",
            schema(&["name"], json!({ "name": name() })),
        ),
        Tool::new(
            UPDATE_NAME,
            "Rename an existing Workspace.",
            schema(
                &["workspace_id", "name"],
                json!({ "workspace_id": identifier(), "name": name() }),
            ),
        ),
        Tool::new(
            ARCHIVE_NAME,
            "Archive a Workspace. Archiving the caller's only active Workspace is refused.",
            schema(&["workspace_id"], json!({ "workspace_id": identifier() })),
        ),
    ]
}

fn identifier() -> Value {
    json!({ "type": "string", "description": "Workspace identifier" })
}

fn name() -> Value {
    json!({ "type": "string", "description": "Human readable Workspace name" })
}

fn schema(required: &[&str], properties: Value) -> Arc<Map<String, Value>> {
    let document = json!({
        "type": "object",
        "properties": properties,
        "required": required,
    });
    Arc::new(document.as_object().cloned().unwrap_or_else(Map::new))
}
