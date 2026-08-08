use super::context::DownstreamContext;

#[test]
fn signed_context_has_canonical_versioned_headers() {
    let context = DownstreamContext::with_parts(
        "test-secret",
        "user_123",
        "workspace_456",
        1_725_000_000,
        "nonce-abc",
    );

    let headers = context.headers().unwrap();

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
