use rmcp::{ErrorData as McpError, model::CallToolResponse};

use super::call_result::tool_call_outcome;
use crate::mcp::create_mcp_tool_call_result::{
    create_failed_mcp_tool_call_result, create_successful_mcp_tool_call_result,
};
use crate::product_analytics::ToolCallOutcome;

#[test]
fn tool_error_result_is_reported_as_error() {
    let result = Ok(CallToolResponse::from(create_failed_mcp_tool_call_result(
        "boom",
    )));
    assert!(matches!(tool_call_outcome(&result), ToolCallOutcome::Error));
}

#[test]
fn protocol_error_is_reported_as_error() {
    let result = Err(McpError::internal_error("boom", None));
    assert!(matches!(tool_call_outcome(&result), ToolCallOutcome::Error));
}

#[test]
fn successful_result_is_reported_as_ok() {
    let result = Ok(CallToolResponse::from(
        create_successful_mcp_tool_call_result(&serde_json::json!({})),
    ));
    assert!(matches!(tool_call_outcome(&result), ToolCallOutcome::Ok));
}
