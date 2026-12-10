use super::{
    McpBearerTokenValidator,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

fn verified_authentication_service_response() -> AuthenticationServiceVerificationResponse {
    AuthenticationServiceVerificationResponse {
        user_id: "auth0|ofek".into(),
        workspace_ids: vec!["workspace-main".into()],
        scopes: vec!["fideslayer:read".into()],
        _requested_capabilities: vec![],
        effective_capabilities: vec![],
        _can_request_write: false,
        name: Some("Dana K.".into()),
        client_name: None,
    }
}

#[test]
fn creates_authenticated_mcp_principal_for_requested_workspace() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "workspace-main".parse().unwrap(),
    );

    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .expect("verified workspace member");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id.as_deref(), Some("workspace-main"));
}

#[test]
fn creates_workspace_discovery_principal_without_a_workspace_header() {
    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &http::HeaderMap::new(),
        "fideslayer:read",
    )
    .expect("authenticated discovery request");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id, None);
    assert_eq!(principal.workspace_ids, ["workspace-main"]);
}

#[test]
fn rejects_workspace_not_granted_by_authentication_service() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "other-workspace".parse().unwrap(),
    );

    let error = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .unwrap_err();

    assert_eq!(error, "workspace access denied");
}
