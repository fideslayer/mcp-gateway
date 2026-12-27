use super::create_service_identity_assertion::ServiceIdentityAssertion;
use crate::auth::VerifiedProfile;

#[test]
fn a_non_ascii_name_is_percent_encoded_per_byte_and_signed() {
    let headers = ServiceIdentityAssertion::with_parts(
        "test-secret",
        "user_123",
        "workspace_456",
        1_725_000_000,
        "nonce-abc",
        VerifiedProfile {
            name: Some("אופק K.".to_string()),
            client_name: Some("Third-party MCP client".to_string()),
        },
    )
    .signed_headers()
    .unwrap();

    assert_eq!(
        headers["x-fideslayer-context-name"],
        "%D7%90%D7%95%D7%A4%D7%A7%20K."
    );
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "184805d1e99c828702e3175727b71fe7abea10eb1c87a824287b029adca901ec"
    );
}
