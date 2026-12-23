use serde_json::Value;

/// Server errors hide the service text; the trace code links the caller to the log.
/// Client errors name the downstream error text so agents can act on it.
pub(super) fn rejected_request_message(
    status: reqwest::StatusCode,
    body: &Value,
    trace_code: Option<&str>,
    read_only: bool,
) -> String {
    if status.is_server_error() {
        let trace = trace_code.map_or_else(String::new, |c| format!(" Trace code: {c}."));
        let code = status.as_u16();
        let advice = if read_only {
            "Try again."
        } else {
            write_advice()
        };
        return format!(
            "Service request failed (HTTP {code}). The service failed, and the fault is on our side. {advice}{trace}"
        );
    }
    match downstream_error_summary(body) {
        Some(error) => format!("Service request failed (HTTP {}): {error}", status.as_u16()),
        None => format!("Service request failed (HTTP {})", status.as_u16()),
    }
}

/// Warns that a change may already be applied, so the caller checks before it retries.
pub(super) fn write_advice() -> &'static str {
    "A change can be applied already: check before you try again."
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
