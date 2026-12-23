use crate::{
    mcp::available_mcp_tool_catalog::AvailableMcpTool, request_trace_code::request_trace_code,
};
use http::{HeaderMap, HeaderValue, request::Parts};
use rmcp::ErrorData as McpError;
use serde_json::Value;
use tracing::warn;

use super::{
    create_discovery_catalog_result::DISCOVERY_TOKEN_HEADER,
    map_owning_service_failure_to_mcp_error::owning_service_could_not_be_reached,
};

/// Reads the JSON body; a body that is not JSON becomes Null. A successful reply whose
/// body runs out of time is an error, never an empty success.
pub(super) async fn read_owning_service_body(
    response: reqwest::Response,
    tool: &AvailableMcpTool,
    parts: &Parts,
) -> Result<Value, McpError> {
    let succeeded = response.status().is_success();
    if succeeded && tool.name == "registry__list_flows" {
        log_dropped_discovery_token(&tool.name, response.headers(), parts);
    }
    match response.json::<Value>().await {
        Err(error) if succeeded && error.is_timeout() => Err(owning_service_could_not_be_reached(
            tool,
            &error.without_url(),
            parts,
        )),
        body => Ok(body.unwrap_or(Value::Null)),
    }
}

/// Says why the flow list will reach the caller without its discovery token.
/// Never logs the header value.
fn log_dropped_discovery_token(tool_name: &str, headers: &HeaderMap, parts: &Parts) {
    let reason = match headers.get(DISCOVERY_TOKEN_HEADER).map(HeaderValue::to_str) {
        Some(Ok(_)) => return,
        Some(Err(_)) => "unreadable",
        None => "missing",
    };
    let trace_code = request_trace_code(&parts.extensions);
    warn!(
        tool = %tool_name,
        reason,
        trace_code = trace_code.as_deref().map(tracing::field::display),
        "discovery token not returned to the caller"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::log_buffer_test_support::LogBuffer;
    use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;

    #[tokio::test]
    async fn logs_a_dropped_discovery_token_without_its_value() {
        let logs = LogBuffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(logs.clone())
            .with_ansi(false)
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);
        let mut tool = read_only_available_mcp_tool("http://unused".into());
        tool.name = "registry__list_flows".into();
        let parts = http::Request::new(()).into_parts().0;
        let unreadable = HeaderValue::from_bytes(b"secret\xff").unwrap();
        for (token, reason) in [(None, "missing"), (Some(unreadable), "unreadable")] {
            let mut reply = http::Response::new("[]");
            if let Some(token) = token {
                reply.headers_mut().insert(DISCOVERY_TOKEN_HEADER, token);
            }
            let body = read_owning_service_body(reply.into(), &tool, &parts).await;
            assert_eq!(body.unwrap(), serde_json::json!([]));
            let logs = logs.contents();
            assert!(logs.contains(&format!("reason=\"{reason}\"")), "{logs}");
        }
        let logs = logs.contents();
        assert!(logs.contains("tool=registry__list_flows"), "{logs}");
        assert!(!logs.contains("secret"), "{logs}");
        assert!(!logs.contains("trace_code"), "{logs}");
    }
}
