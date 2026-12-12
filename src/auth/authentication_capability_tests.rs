use super::{
    McpBearerTokenValidator,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

#[test]
fn preserves_effective_write_capability_from_authentication_service() {
    let verified = capability_response(&serde_json::json!({
        "requested_capabilities": ["read", "write"],
        "effective_capabilities": ["read", "write"],
        "scopes": ["fideslayer:read", "fideslayer:write"],
        "can_request_write": true,
    }));
    let principal = verified_principal(verified);

    assert_eq!(principal.effective_capabilities, ["read", "write"]);
    assert!(principal.can_write("fideslayer:write"));
}

#[test]
fn defaults_missing_capability_fields_to_no_write_capability() {
    let principal = verified_principal(capability_response(&serde_json::json!({})));

    assert!(principal.effective_capabilities.is_empty());
    assert!(!principal.can_write("fideslayer:write"));
}

fn verified_principal(
    verified: AuthenticationServiceVerificationResponse,
) -> super::AuthenticatedMcpPrincipal {
    McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified,
        &http::HeaderMap::new(),
        "fideslayer:read",
    )
    .unwrap()
}

fn capability_response(extra: &serde_json::Value) -> AuthenticationServiceVerificationResponse {
    let mut response = serde_json::json!({
        "user_id": "auth0|ofek",
        "workspace_ids": ["workspace-main"],
        "scopes": ["fideslayer:read"],
    });
    response
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    serde_json::from_value(response).unwrap()
}
