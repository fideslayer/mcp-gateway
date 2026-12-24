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
fn absent_client_name_is_sent_as_an_empty_signed_value() {
    let headers = assertion(VerifiedProfile {
        name: Some("\u{5d0}\u{5d5}\u{5e4}\u{5e7}".to_string()),
        client_name: None,
    })
    .signed_headers()
    .unwrap();

    assert_eq!(
        headers["x-fideslayer-context-name"],
        "%D7%90%D7%95%D7%A4%D7%A7"
    );
    assert_eq!(headers["x-fideslayer-context-client-name"], "");
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "cd5a5be4920f8f312893e5ad418bb932fc2b6e0168a783fdf0631a90d8b0d49f"
    );
}
