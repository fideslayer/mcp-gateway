use crate::error_reply::SignInFailure;
use http::HeaderMap;

use super::{
    AuthenticatedMcpPrincipal, McpBearerTokenValidator,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

impl McpBearerTokenValidator {
    pub(super) fn authenticated_principal_from_verification_response(
        verified: AuthenticationServiceVerificationResponse,
        headers: &HeaderMap,
        required_scope: &str,
    ) -> Result<AuthenticatedMcpPrincipal, SignInFailure> {
        if verified.user_id.trim().is_empty() {
            return Err(SignInFailure::TokenSubjectMissing);
        }
        if !verified.scopes.iter().any(|scope| scope == required_scope) {
            return Err(SignInFailure::RequiredScopeMissing);
        }
        let workspace_id = requested_workspace_id(headers);
        if workspace_id.is_some_and(|id| !verified.workspace_ids.iter().any(|value| value == id)) {
            return Err(SignInFailure::WorkspaceAccessDenied);
        }
        Ok(AuthenticatedMcpPrincipal {
            subject: verified.user_id,
            workspace_id: workspace_id.map(str::to_owned),
            workspace_ids: verified.workspace_ids,
            scopes: verified.scopes,
            effective_capabilities: verified.effective_capabilities,
        })
    }
}

fn requested_workspace_id(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-fideslayer-workspace-id")
        .and_then(|value| value.to_str().ok())
        .filter(|value| is_safe_id(value))
}

fn is_safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'@')
        })
}
