/// Why the sign-in check refused a request. `src/auth` returns it, so a new or
/// renamed case cannot fall back to another message without a compile error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}", RefusalReason::SignIn(*self).label())]
pub(crate) enum SignInFailure {
    MissingBearerToken,
    TokenRejected,
    /// Our outage. `retry_after` is the Retry-After to send, in seconds.
    AuthServiceUnavailable {
        retry_after: u64,
    },
    TokenSubjectMissing,
    RequiredScopeMissing,
    WorkspaceAccessDenied,
}

/// Why the gateway refused, with no request data. It picks the message and is logged.
#[derive(Clone, Copy)]
pub(crate) enum RefusalReason {
    SignIn(SignInFailure),
    McpBodyTooLarge,
}

impl RefusalReason {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::SignIn(SignInFailure::MissingBearerToken) => "missing bearer token",
            Self::SignIn(SignInFailure::TokenRejected) => "token rejected",
            Self::SignIn(SignInFailure::AuthServiceUnavailable { .. }) => {
                "authentication service unavailable"
            }
            Self::SignIn(SignInFailure::TokenSubjectMissing) => "token subject missing",
            Self::SignIn(SignInFailure::RequiredScopeMissing) => "required scope missing",
            Self::SignIn(SignInFailure::WorkspaceAccessDenied) => "workspace access denied",
            Self::McpBodyTooLarge => "mcp request body too large",
        }
    }
}

/// `None` is a 401 that no sign-in check explained.
pub(super) const fn sign_in_message(failure: Option<SignInFailure>) -> &'static str {
    use SignInFailure as Failure;
    match failure {
        Some(Failure::MissingBearerToken) => {
            "Sign-in is needed. Connect from your MCP app and sign in."
        }
        Some(Failure::AuthServiceUnavailable { .. }) => {
            "We could not check your sign-in. The fault is ours. Try again in a moment."
        }
        Some(Failure::RequiredScopeMissing) => {
            "This sign-in does not give MCP access. Connect again from your app and allow access."
        }
        Some(Failure::WorkspaceAccessDenied) => {
            "This sign-in cannot use that workspace. Check the workspace id and send it again."
        }
        Some(Failure::TokenRejected | Failure::TokenSubjectMissing) | None => {
            "We could not confirm your sign-in. Connect again from your app. \
             If it repeats, the fault is ours: send us the trace code."
        }
    }
}
