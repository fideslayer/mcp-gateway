//! Each way a tool call can fail, and the one mapping of those errors to MCP replies.

use rmcp::{ErrorData as McpError, model::CallToolRequestMethod, model::CallToolResult};
use thiserror::Error;

use crate::mcp::create_mcp_tool_call_result::create_failed_mcp_tool_call_result;

#[cfg(test)]
mod tests;

#[derive(Debug, Error)]
pub(crate) enum ToolError {
    #[error("HTTP request context missing")]
    HttpRequestContextMissing,
    #[error("Tool not found")]
    ToolNotFound,
    #[error("Authentication context missing")]
    PrincipalMissing,
    #[error("Authentication context missing")]
    BearerMissing,
    #[error("Authentication context missing")]
    MutationBearerMissing,
    #[error("workspace_id is required")]
    WorkspaceIdRequired,
    #[error("workspace selection conflict")]
    WorkspaceSelectionConflict,
    #[error("workspace access denied")]
    WorkspaceAccessDenied,
    #[error("Workspace selection required")]
    MutationWorkspaceRequired,
    #[error("Required scope missing")]
    RequiredScopeMissing,
    #[error("Effective write capability missing")]
    WriteCapabilityMissing,
    #[error("Mutation authorization denied")]
    MutationAuthorizationDenied,
    #[error("Authorization service unavailable. Try again.")]
    MutationAuthorizationUnavailable,
    #[error("{0} must be an object")]
    ArgumentGroupNotObject(&'static str),
    #[error("Required path parameter missing: {0}")]
    MissingPathParameter(String),
    #[error(
        "Path parameter value cannot be used: {0}. Send a string, number or boolean that is not empty, `.` or `..` and has no tab or line break."
    )]
    UnusablePathParameter(String),
    #[error("Service unavailable")]
    SignedIdentityUnavailable,
    #[error("Service unavailable")]
    ServiceUnreachable,
    #[error("The service did not answer in time. Try again.")]
    ReadTimedOut,
    #[error(
        "The service did not answer in time. The change may already be done. Read the current state before you repeat the call."
    )]
    ChangeTimedOut,
    #[error("{0}")]
    ServiceReplyUnreadable(String),
    #[error("Service request failed (HTTP {status}){}", .detail.as_ref().map(|detail| format!(": {detail}")).unwrap_or_default())]
    ServiceRequestFailed { status: u16, detail: Option<String> },
}

impl ToolError {
    /// `Ok` is a failed tool result that the caller reads; `Err` is a JSON-RPC error.
    pub(crate) fn into_reply<T: From<CallToolResult>>(self) -> Result<T, McpError> {
        let message = self.to_string();
        Err(match self {
            Self::MutationBearerMissing
            | Self::MutationWorkspaceRequired
            | Self::RequiredScopeMissing
            | Self::WriteCapabilityMissing
            | Self::MutationAuthorizationDenied
            | Self::MutationAuthorizationUnavailable
            | Self::ServiceRequestFailed { .. } => {
                return Ok(create_failed_mcp_tool_call_result(message).into());
            }
            Self::ToolNotFound => McpError::method_not_found::<CallToolRequestMethod>(),
            Self::BearerMissing => McpError::invalid_request(message, None),
            Self::WorkspaceIdRequired
            | Self::WorkspaceSelectionConflict
            | Self::WorkspaceAccessDenied
            | Self::ArgumentGroupNotObject(_)
            | Self::MissingPathParameter(_)
            | Self::UnusablePathParameter(_) => McpError::invalid_params(message, None),
            Self::HttpRequestContextMissing
            | Self::PrincipalMissing
            | Self::SignedIdentityUnavailable
            | Self::ServiceUnreachable
            | Self::ReadTimedOut
            | Self::ChangeTimedOut
            | Self::ServiceReplyUnreadable(_) => McpError::internal_error(message, None),
        })
    }
}
