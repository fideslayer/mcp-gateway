use serde_json::Value;

/// The caller's request can cause these statuses; every other failed status is our fault.
pub(super) fn is_caller_fault(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 400 | 403..=405 | 409 | 413 | 415 | 422)
}

/// Our faults hide the service text; caller faults name the downstream error text.
pub(super) fn rejected_request_message(status: reqwest::StatusCode, body: &Value) -> String {
    if !is_caller_fault(status) {
        return format!(
            "Service request failed (HTTP {}). The service failed, and the fault is on our side.",
            status.as_u16()
        );
    }
    match downstream_error_summary(body) {
        Some(error) => format!("Service request failed (HTTP {}): {error}", status.as_u16()),
        None => format!("Service request failed (HTTP {})", status.as_u16()),
    }
}

pub(super) fn downstream_error_summary(body: &Value) -> Option<String> {
    let error = body
        .get("error")?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!error.is_empty()).then(|| error.chars().take(240).collect())
}
