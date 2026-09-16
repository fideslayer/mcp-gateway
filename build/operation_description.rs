use serde_json::{Map, Value};

pub fn description(operation: &Map<String, Value>, fallback: &str) -> String {
    let summary = operation
        .get("summary")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let detail = operation
        .get("description")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    match (summary, detail) {
        (Some(summary), Some(detail)) if summary != detail => format!("{summary}\n\n{detail}"),
        (Some(text), _) | (_, Some(text)) => text.to_string(),
        _ => fallback.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::description;
    use serde_json::json;

    #[test]
    fn preserves_source_summary_and_detail_with_fallbacks() {
        for (operation, expected) in [
            (
                json!({"summary":"Summary", "description":"Detail"}),
                "Summary\n\nDetail",
            ),
            (json!({"summary":"Same", "description":"Same"}), "Same"),
            (json!({"summary":"Summary"}), "Summary"),
            (json!({"description":"Detail"}), "Detail"),
            (json!({"summary":"", "description":""}), "fallback"),
            (json!({}), "fallback"),
        ] {
            assert_eq!(
                description(operation.as_object().unwrap(), "fallback"),
                expected
            );
        }
    }
}
