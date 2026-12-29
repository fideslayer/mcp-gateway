use super::ToolError;

impl ToolError {
    /// A fixed cause for the log. It holds no error or downstream text.
    pub(crate) fn reason(&self) -> &'static str {
        match self {
            Self::HttpRequestContextMissing => "http_request_context_missing",
            Self::ToolNotFound => "tool_not_found",
            Self::PrincipalMissing => "principal_missing",
            Self::BearerMissing => "bearer_missing",
            Self::MutationBearerMissing => "mutation_bearer_missing",
            Self::WorkspaceIdRequired => "workspace_id_required",
            Self::WorkspaceSelectionConflict => "workspace_selection_conflict",
            Self::WorkspaceAccessDenied => "workspace_access_denied",
            Self::MutationWorkspaceRequired => "workspace_selection_required",
            Self::RequiredScopeMissing => "required_scope_missing",
            Self::WriteCapabilityMissing => "write_capability_missing",
            Self::MutationAuthorizationDenied => "mutation_authorization_denied",
            Self::MutationAuthorizationUnavailable => "mutation_authorization_unavailable",
            Self::ArgumentGroupNotObject(_) => "argument_group_not_object",
            Self::MissingPathParameter(_) => "missing_path_parameter",
            Self::UnusablePathParameter(_) => "unusable_path_parameter",
            Self::SignedIdentityUnavailable => "signed_identity_unavailable",
            Self::ServiceUnreachable => "service_unreachable",
            Self::ReadTimedOut => "read_timed_out",
            Self::ChangeTimedOut => "change_timed_out",
            Self::ServiceReplyUnreadable(_) => "service_reply_unreadable",
            Self::ServiceRequestFailed { .. } => "service_request_failed",
        }
    }
}
