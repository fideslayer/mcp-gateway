use rmcp::{ErrorData as McpError, model::CallToolResult, model::ErrorCode};

use super::ToolError;
use crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result;

impl ToolError {
    /// The reply as the tool handler builds it.
    pub(crate) fn into_tool_reply(self) -> Result<CallToolResult, McpError> {
        self.into_reply()
    }

    /// For tests of errors that are JSON-RPC errors.
    pub(crate) fn into_mcp_error(self) -> McpError {
        self.into_reply::<CallToolResult>().unwrap_err()
    }
}

#[test]
fn refusals_are_failed_tool_results() {
    for (error, message) in [
        (
            ToolError::MutationBearerMissing,
            "Authentication context missing",
        ),
        (
            ToolError::MutationWorkspaceRequired,
            "Workspace selection required",
        ),
        (ToolError::RequiredScopeMissing, "Required scope missing"),
        (
            ToolError::WriteCapabilityMissing,
            "Effective write capability missing",
        ),
        (
            ToolError::MutationAuthorizationDenied,
            "Mutation authorization denied",
        ),
        (
            ToolError::MutationAuthorizationUnavailable,
            "Authorization service unavailable. Try again.",
        ),
        (
            ToolError::ServiceRequestFailed {
                status: 409,
                detail: Some("Run already started".into()),
            },
            "Service request failed (HTTP 409): Run already started",
        ),
    ] {
        let reply = error.into_reply::<CallToolResult>().unwrap();
        assert_eq!(reply, create_failed_mcp_tool_call_result(message));
    }
}

#[test]
fn protocol_errors_keep_their_code_and_carry_no_data() {
    for (error, code) in [
        (ToolError::ToolNotFound, ErrorCode::METHOD_NOT_FOUND),
        (ToolError::BearerMissing, ErrorCode::INVALID_REQUEST),
        (ToolError::WorkspaceAccessDenied, ErrorCode::INVALID_PARAMS),
        (ToolError::PrincipalMissing, ErrorCode::INTERNAL_ERROR),
        (ToolError::ServiceUnreachable, ErrorCode::INTERNAL_ERROR),
    ] {
        let reply = error.into_reply::<CallToolResult>().unwrap_err();
        assert_eq!((reply.code, reply.data), (code, None));
    }
}

#[test]
fn an_unknown_tool_reply_names_the_method() {
    let reply = ToolError::ToolNotFound.into_mcp_error();
    assert_eq!(reply.message, "tools/call");
}
