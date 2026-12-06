use serde_json::{Value, json};

use crate::gateway_configuration::PostHogConfiguration;

pub(crate) const EVENT_NAME: &str = "mcp tool called";

/// Client-supplied names never reach PostHog. Only known tool names pass through.
pub(crate) fn reported_tool_name(requested: &str, known: bool) -> String {
    if known {
        requested.to_owned()
    } else {
        "unknown".to_owned()
    }
}

pub(crate) enum ToolCallOutcome {
    Ok,
    Error,
}

/// Everything an event may carry. Arguments and results are never part of it.
pub(crate) struct ToolCallEvent {
    pub distinct_id: String,
    pub tool: String,
    pub outcome: ToolCallOutcome,
    pub duration_ms: u64,
    pub can_write: bool,
    pub started_at: chrono::DateTime<chrono::Utc>,
}

/// Returns the capture payload, or `None` when product events are disabled.
pub(crate) fn plan_tool_call_event(
    config: Option<&PostHogConfiguration>,
    event: &ToolCallEvent,
    timestamp: &str,
) -> Option<(String, Value)> {
    let config = config?;
    let outcome = match event.outcome {
        ToolCallOutcome::Ok => "ok",
        ToolCallOutcome::Error => "error",
    };
    let payload = json!({
        "api_key": config.project_token,
        "event": EVENT_NAME,
        "distinct_id": event.distinct_id,
        "timestamp": timestamp,
        "properties": {
            "tool": event.tool,
            "outcome": outcome,
            "duration_ms": event.duration_ms,
            "can_write": event.can_write,
            "$geoip_disable": true,
        },
    });
    Some((format!("{}/i/v0/e/", config.host), payload))
}
