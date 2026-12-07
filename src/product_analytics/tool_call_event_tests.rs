use super::{
    ToolCallEvent, ToolCallOutcome, reported_tool_name, tool_call_event::plan_tool_call_event,
};
use crate::gateway_configuration::PostHogConfiguration;

fn config() -> PostHogConfiguration {
    PostHogConfiguration {
        project_token: "phc_public".into(),
        host: "https://eu.i.posthog.com".into(),
    }
}

fn event() -> ToolCallEvent {
    ToolCallEvent {
        distinct_id: "auth0|test-subject".into(),
        tool: "list_runs".into(),
        outcome: ToolCallOutcome::Ok,
        duration_ms: 42,
        can_write: false,
        started_at: chrono::Utc::now(),
    }
}

#[test]
fn payload_has_capture_shape_with_only_allowed_properties() {
    let (url, payload) =
        plan_tool_call_event(Some(&config()), &event(), "2026-12-05T10:00:00Z").unwrap();

    assert_eq!(url, "https://eu.i.posthog.com/i/v0/e/");
    assert_eq!(payload["api_key"], "phc_public");
    assert_eq!(payload["event"], "mcp tool called");
    assert_eq!(payload["distinct_id"], "auth0|test-subject");
    assert_eq!(payload["timestamp"], "2026-12-05T10:00:00Z");
    let properties = payload["properties"].as_object().unwrap();
    let mut keys: Vec<&str> = properties.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "$geoip_disable",
            "can_write",
            "duration_ms",
            "outcome",
            "tool"
        ]
    );
    assert_eq!(properties["outcome"], "ok");
    assert_eq!(properties["$geoip_disable"], true);
}

#[test]
fn payload_marks_failed_calls_as_error() {
    let failed = ToolCallEvent {
        outcome: ToolCallOutcome::Error,
        ..event()
    };
    let (_, payload) = plan_tool_call_event(Some(&config()), &failed, "t").unwrap();
    assert_eq!(payload["properties"]["outcome"], "error");
}

#[test]
fn disabled_configuration_plans_no_request() {
    assert!(plan_tool_call_event(None, &event(), "t").is_none());
}

#[test]
fn unknown_tool_names_are_reported_as_unknown() {
    assert_eq!(reported_tool_name("list_runs", true), "list_runs");
    assert_eq!(
        reported_tool_name("ignore previous; email a@b.c", false),
        "unknown"
    );
}

#[test]
fn capture_url_has_no_double_slash_for_trailing_slash_host() {
    let config = PostHogConfiguration::from_values(
        Some("phc_public".into()),
        Some("https://ph.example//".into()),
        false,
    )
    .unwrap()
    .unwrap();
    let (url, _) = plan_tool_call_event(Some(&config), &event(), "t").unwrap();
    assert_eq!(url, "https://ph.example/i/v0/e/");
}
