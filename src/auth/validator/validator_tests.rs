use super::{AuthServicePrincipal, Authenticator};

fn verified_principal() -> AuthServicePrincipal {
    AuthServicePrincipal {
        user_id: "auth0|ofek".into(),
        workspace_ids: vec!["workspace-main".into()],
        scopes: vec!["fideslayer:read".into()],
    }
}

#[test]
fn projects_a_verified_member_for_the_requested_workspace() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "workspace-main".parse().unwrap(),
    );

    let principal = Authenticator::principal_from_verified_response(
        verified_principal(),
        &headers,
        "fideslayer:read",
    )
    .expect("verified workspace member");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id, "workspace-main");
}

#[test]
fn uses_the_only_verified_workspace_when_the_client_omits_a_selection() {
    let headers = http::HeaderMap::new();
    let principal = Authenticator::principal_from_verified_response(
        verified_principal(),
        &headers,
        "fideslayer:read",
    )
    .expect("sole verified workspace");

    assert_eq!(principal.workspace_id, "workspace-main");
}

#[test]
fn rejects_workspace_not_granted_by_auth_service() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "other-workspace".parse().unwrap(),
    );

    let error = Authenticator::principal_from_verified_response(
        verified_principal(),
        &headers,
        "fideslayer:read",
    )
    .unwrap_err();

    assert_eq!(error, "workspace access denied");
}
