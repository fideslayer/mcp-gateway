use super::create_service_identity_assertion::ServiceIdentityAssertion;

#[test]
fn creates_canonical_signed_service_identity_headers() {
    let assertion = ServiceIdentityAssertion::with_parts(
        "test-secret",
        "user_123",
        "workspace_456",
        1_725_000_000,
        "nonce-abc",
    );

    let headers = assertion.signed_headers().unwrap();

    assert_eq!(headers["x-fideslayer-context-version"], "v1");
    assert_eq!(headers["x-fideslayer-context-sub"], "user_123");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert_eq!(headers["x-fideslayer-context-issued-at"], "1725000000");
    assert_eq!(headers["x-fideslayer-context-nonce"], "nonce-abc");
    assert_eq!(
        headers["x-fideslayer-context-signature"],
        "3ea66ff4b7104a2fe55a9e9465bbd20254e56ab42449da59c6eef6e205299040"
    );
    assert!(!headers.contains_key("authorization"));
    assert!(!headers.contains_key("x-fideslayer-principal-sub"));
}
