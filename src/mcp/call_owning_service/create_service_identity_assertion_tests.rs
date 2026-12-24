use super::create_service_identity_assertion::ServiceIdentityAssertion;
use crate::auth::VerifiedProfile;

fn assertion(profile: VerifiedProfile) -> ServiceIdentityAssertion {
    ServiceIdentityAssertion::with_parts(
        "test-secret",
        "user_123",
        "workspace_456",
        1_725_000_000,
        "nonce-abc",
        profile,
    )
}

#[test]
fn creates_canonical_signed_service_identity_headers() {
    let headers = assertion(VerifiedProfile::default())
        .signed_headers()
        .unwrap();

    assert_eq!(headers["x-fideslayer-context-version"], "v2");
    assert_eq!(headers["x-fideslayer-context-sub"], "user_123");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert_eq!(headers["x-fideslayer-context-issued-at"], "1725000000");
    assert_eq!(headers["x-fideslayer-context-nonce"], "nonce-abc");
    assert_eq!(headers["x-fideslayer-context-channel"], "mcp");
    assert_eq!(headers["x-fideslayer-context-credential-type"], "mcp_oauth");
    assert_eq!(headers["x-fideslayer-context-client"], "-");
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "7a73d6facb101d531ba24695eb72c8871f635a31cb9f1c3a0c731436fe9d73c4"
    );
    assert!(!headers.contains_key("x-fideslayer-context-name"));
    assert!(!headers.contains_key("x-fideslayer-context-client-name"));
    assert!(!headers.contains_key("authorization"));
    assert!(!headers.contains_key("x-fideslayer-principal-sub"));
}

#[test]
fn signs_and_sends_present_names_percent_encoded() {
    let headers = assertion(VerifiedProfile {
        name: Some("Dana K.".to_string()),
        client_name: Some("Claude Code".to_string()),
    })
    .signed_headers()
    .unwrap();

    assert_eq!(headers["x-fideslayer-context-name"], "Dana%20K.");
    assert_eq!(headers["x-fideslayer-context-client-name"], "Claude%20Code");
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "2a05e17d257c16c0a187bcce00ca16d913ec77467f6fea43f10320e44104fa2e"
    );
}

#[test]
fn absent_person_name_still_signs_the_client_label() {
    let headers = assertion(VerifiedProfile {
        name: None,
        client_name: Some("Third-party MCP client".to_string()),
    })
    .signed_headers()
    .unwrap();

    assert_eq!(headers["x-fideslayer-context-name"], "");
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "19ccadcf9dabaf10be0aebca08bb7f3d321e144e9b15ac1edab1689353a9ce7d"
    );
}
