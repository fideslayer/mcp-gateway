use rmcp::model::ErrorCode;
use serde_json::{Map, Value};

/// The library's message for an unknown method is the bare method name. Says what is
/// wrong with it. Returns whether it changed the message.
pub(super) fn word_method_not_found(code: i64, error: &mut Map<String, Value>) -> bool {
    if code == i64::from(ErrorCode::METHOD_NOT_FOUND.0)
        && let Some(Value::String(message)) = error.get_mut("message")
        // The library's bare method name has no space; a worded message has one.
        && !message.contains(' ')
    {
        message.insert_str(0, "Method not found: ");
        return true;
    }
    false
}
