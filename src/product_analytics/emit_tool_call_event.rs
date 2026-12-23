use crate::trusted_http_client::transport_error_kind;
use std::time::Duration;

use serde_json::Value;
use tracing::Instrument;

use super::tool_call_event::{ToolCallEvent, plan_tool_call_event};
use crate::gateway_configuration::PostHogConfiguration;

const CAPTURE_TIMEOUT: Duration = Duration::from_secs(2);

/// Fire-and-forget: the tool call never waits for, or fails because of, PostHog.
pub(crate) fn emit_tool_call_event(
    client: &reqwest::Client,
    config: Option<&PostHogConfiguration>,
    event: &ToolCallEvent,
) {
    let timestamp = event.started_at.to_rfc3339();
    let Some((url, payload)) = plan_tool_call_event(config, event, &timestamp) else {
        return;
    };
    let client = client.clone();
    // Detached capture tasks are dropped at shutdown, which is acceptable for analytics.
    tokio::spawn(async move { capture(&client, &url, &payload).await }.in_current_span());
}

async fn capture(client: &reqwest::Client, url: &str, payload: &Value) {
    let result = crate::gateway_observability::request(client, reqwest::Method::POST, url)
        .timeout(CAPTURE_TIMEOUT)
        .json(payload)
        .send()
        .await;
    match result {
        Ok(response) if response.status().is_success() => {}
        Ok(response) => tracing::warn!(status = %response.status(), "posthog capture rejected"),
        Err(error) => {
            tracing::warn!(reason = %transport_error_kind(&error), "posthog capture failed")
        }
    }
}
