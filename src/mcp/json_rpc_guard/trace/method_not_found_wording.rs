use rmcp::model::ErrorCode;
use serde_json::{Map, Value};

/// The library sends an unknown method as a bare method name, with no words.
/// Adds `Method not found: ` to it. The gateway's own unknown-tool reply
/// (`Tool not found`) keeps its wording. Returns whether it changed the message.
pub(super) fn word_method_not_found(code: i64, error: &mut Map<String, Value>) -> bool {
    if code == i64::from(ErrorCode::METHOD_NOT_FOUND.0)
        && let Some(Value::String(message)) = error.get_mut("message")
        && message != "Tool not found"
        && !message.starts_with("Method not found: ")
    {
        message.insert_str(0, "Method not found: ");
        return true;
    }
    false
}
