use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::json;
use tracing_subscriber::{fmt, layer::SubscriberExt, registry};

use super::*;
use crate::auth::log_buffer_test_support::LogBuffer;

const CODE: &str = "0af7651916cd43dd8448eb211c80319c";

#[test]
fn invalid_params_error_carries_the_code_in_message_and_data() {
    let error = McpError::invalid_params("bad input", Some(json!({ "field": "name" })));
    let error = add_trace_code(Err(error), CODE, "search", None).unwrap_err();
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert_eq!(
        error.message.to_string(),
        format!("bad input; trace code {CODE}")
    );
    assert_eq!(
        error.data,
        Some(json!({ "field": "name", "trace_id": CODE }))
    );
}

#[test]
fn internal_error_carries_the_code_in_message_and_data() {
    let error = McpError::internal_error("Service unavailable", None);
    let error = add_trace_code(Err(error), CODE, "search", None).unwrap_err();
    assert_eq!(
        error.message.to_string(),
        format!("Service unavailable; trace code {CODE}")
    );
    assert_eq!(error.data, Some(json!({ "trace_id": CODE })));
}

#[test]
fn failed_tool_result_gets_a_trace_code_text_block() {
    let reply = CallToolResult::error(vec![ContentBlock::text("upstream failed")]);
    let result = add_trace_code(Ok(CallToolResponse::Complete(reply)), CODE, "search", None);
    let expected = CallToolResult::error(vec![
        ContentBlock::text("upstream failed"),
        ContentBlock::text(format!("trace code {CODE}")),
    ]);
    match result {
        Ok(CallToolResponse::Complete(result)) => assert_eq!(result, expected),
        _ => panic!("expected a complete reply"),
    }
}

#[test]
fn successful_tool_result_stays_unchanged_with_a_code() {
    let reply = CallToolResult::success(vec![ContentBlock::text("done")]);
    match add_trace_code(
        Ok(CallToolResponse::Complete(reply.clone())),
        CODE,
        "search",
        None,
    ) {
        Ok(CallToolResponse::Complete(kept)) => assert_eq!(kept, reply),
        _ => panic!("expected a complete reply"),
    }
}

#[test]
fn each_tool_error_logs_one_event_with_code_and_tool_but_not_the_text() {
    let logs = LogBuffer::default();
    let fmt = fmt::layer().with_ansi(false).with_writer(logs.clone());
    // A second dispatcher keeps tracing-core out of its single-dispatcher mode.
    let _second = tracing::Dispatch::new(registry());
    let _guard = tracing::subscriber::set_default(registry().with(fmt));
    let internal = McpError::internal_error("secret detail", None);
    let _ = add_trace_code(Err(internal), CODE, "search", Some("service_unreachable"));
    let invalid = McpError::invalid_params("bad", None);
    let _ = add_trace_code(Err(invalid), CODE, "search", Some("tool_not_found"));
    let text = logs.contents();
    assert_eq!(text.matches(&format!("trace_code={CODE}")).count(), 2);
    assert_eq!(text.matches("tool=search").count(), 2);
    assert!(text.contains("ERROR"));
    assert!(text.contains("WARN"));
    assert!(text.contains("reason=\"service_unreachable\""));
    assert!(text.contains("reason=\"tool_not_found\""));
    assert!(!text.contains("secret detail"));
}

#[test]
fn failed_tool_result_logs_its_reason_without_text() {
    let logs = LogBuffer::default();
    let fmt = fmt::layer().with_ansi(false).with_writer(logs.clone());
    // A second dispatcher keeps tracing-core out of its single-dispatcher mode.
    let _second = tracing::Dispatch::new(registry());
    let _guard = tracing::subscriber::set_default(registry().with(fmt));
    let reply = CallToolResult::error(vec![ContentBlock::text("upstream says no")]);
    let reply = Ok(CallToolResponse::Complete(reply));
    let _ = add_trace_code(reply, CODE, "search", Some("mutation_authorization_denied"));
    let text = logs.contents();
    assert!(text.contains("reason=\"mutation_authorization_denied\""));
    assert!(!text.contains("upstream says no"));
}
