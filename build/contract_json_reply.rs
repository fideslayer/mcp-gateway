use serde_json::{Map, Value};

/// A 2xx response that declares `application/json` content replies with JSON.
pub(super) fn declares_json_reply(operation: &Map<String, Value>) -> bool {
    operation
        .get("responses")
        .and_then(Value::as_object)
        .is_some_and(|responses| {
            responses.iter().any(|(status, response)| {
                status.starts_with('2')
                    && response
                        .get("content")
                        .and_then(Value::as_object)
                        .is_some_and(|content| content.contains_key("application/json"))
            })
        })
}
