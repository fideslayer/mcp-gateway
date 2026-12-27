use serde_json::Value;

use super::tool_error::ToolError;

/// The caller's request can cause these statuses; every other failed status is our fault.
pub(super) fn is_caller_fault(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 400 | 403..=405 | 409 | 413 | 415 | 422)
}

/// Names the downstream HTTP status and error text so callers can act on them.
pub(super) fn rejected_request_error(status: reqwest::StatusCode, body: &Value) -> ToolError {
    ToolError::ServiceRequestFailed {
        status: status.as_u16(),
        detail: downstream_error_summary(body),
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
