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

const RUN_ORDER_OPERATIONS: [&str; 5] = [
    "create_run_for_flow",
    "set_run_plan",
    "execute_run",
    "submit_run_result",
    "review_run",
];
const RUN_ORDER: &str = "Run order: create_run_for_flow -> set_run_plan -> execute_run -> submit_run_result -> review_run.";

/// Registry text plus the gateway-side run order for the run tools.
pub fn for_operation(operation: &Map<String, Value>, operation_id: &str) -> String {
    let text = description(operation, operation_id);
    if RUN_ORDER_OPERATIONS.contains(&operation_id) {
        format!("{text}\n\n{RUN_ORDER}")
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::{description, for_operation};
    use serde_json::json;

    #[test]
    fn run_tools_state_the_run_order_and_other_tools_do_not() {
        let operation = json!({"summary":"Summary"});
        for id in [
            "create_run_for_flow",
            "set_run_plan",
            "execute_run",
            "submit_run_result",
            "review_run",
        ] {
            let text = for_operation(operation.as_object().unwrap(), id);
            assert!(
                text.ends_with(
                    "Run order: create_run_for_flow -> set_run_plan -> execute_run -> submit_run_result -> review_run."
                ),
                "{id}: {text}"
            );
        }
        assert_eq!(
            for_operation(operation.as_object().unwrap(), "list_runs"),
            "Summary"
        );
    }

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
