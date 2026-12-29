use rmcp::model::{CallToolResponse, ErrorCode};

use super::reply_and_reason;
use crate::mcp::call_owning_service::tool_error::ToolError;
use crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result;

#[test]
fn non_writer_call_to_a_known_write_tool_gives_write_capability_missing() {
    let (reply, reason) = reply_and_reason(Err(ToolError::ToolNotFound), true);
    assert_eq!(reason, Some("write_capability_missing"));
    let Err(reply) = reply else {
        panic!("expected a JSON-RPC error");
    };
    assert_eq!(reply.code, ErrorCode::METHOD_NOT_FOUND);
}

#[test]
fn unknown_tool_gives_tool_not_found() {
    let (_, reason) = reply_and_reason(Err(ToolError::ToolNotFound), false);
    assert_eq!(reason, Some("tool_not_found"));
}

#[test]
fn refused_mutation_keeps_its_failed_result_and_gives_its_reason() {
    let (reply, reason) = reply_and_reason(Err(ToolError::MutationAuthorizationDenied), true);
    assert_eq!(reason, Some("mutation_authorization_denied"));
    let Ok(CallToolResponse::Complete(result)) = reply else {
        panic!("expected a failed tool result");
    };
    assert_eq!(
        result,
        create_failed_mcp_tool_call_result("Mutation authorization denied")
    );
}

#[test]
fn successful_dispatch_has_no_reason() {
    let reply = CallToolResponse::from(create_failed_mcp_tool_call_result("unused"));
    let (result, reason) = reply_and_reason(Ok(reply), true);
    assert_eq!(reason, None);
    assert!(result.is_ok());
}
