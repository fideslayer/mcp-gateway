use http::Extensions;

use super::{
    create_service_identity_assertion::ServiceIdentityAssertion,
    create_signed_service_identity_headers::signed_context_headers,
};
use crate::{auth::VerifiedProfile, auth::log_buffer_test_support::LogBuffer};

fn named_assertion() -> ServiceIdentityAssertion {
    ServiceIdentityAssertion::with_parts(
        "test-secret",
        "user_123",
        "workspace_456",
        1_725_000_000,
        "nonce-abc",
        VerifiedProfile {
            name: Some("Dana K.".to_string()),
            client_name: Some("Third-party MCP client".to_string()),
        },
    )
}

#[test]
fn signed_name_headers_are_marked_sensitive() {
    let headers = named_assertion().signed_headers().unwrap();

    assert!(headers["x-fideslayer-context-name"].is_sensitive());
    assert!(headers["x-fideslayer-context-client-name"].is_sensitive());
    assert!(!headers["x-fideslayer-context-sub"].is_sensitive());
}

#[test]
fn a_request_without_a_verified_profile_sends_no_names_and_no_error() {
    let headers = signed_context_headers(
        "test-secret",
        "user_123",
        Some("workspace_456"),
        &Extensions::new(),
    )
    .unwrap();

    assert!(!headers.contains_key("x-fideslayer-context-name"));
    assert!(!headers.contains_key("x-fideslayer-context-client-name"));
    assert!(headers.contains_key("x-fideslayer-context-signature"));
}

#[test]
fn signing_a_verified_name_writes_no_log_line() {
    let logs = LogBuffer::default();
    let subscriber = || {
        tracing_subscriber::fmt()
            .with_writer(logs.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::TRACE)
            .finish()
    };
    let mut extensions = Extensions::new();
    extensions.insert(VerifiedProfile {
        name: Some("Dana Secret".to_string()),
        client_name: None,
    });
    tracing::subscriber::with_default(subscriber(), || {
        signed_context_headers(
            "test-secret",
            "user_123",
            Some("workspace_456"),
            &extensions,
        )
        .unwrap();
    });
    assert_eq!(logs.contents(), "");

    // The capture works: the missing-profile warning is written to the same buffer.
    tracing::subscriber::with_default(subscriber(), || {
        signed_context_headers(
            "test-secret",
            "user_123",
            Some("workspace_456"),
            &Extensions::new(),
        )
        .unwrap();
    });
    assert!(logs.contents().contains("no verified profile"));
    assert!(!logs.contents().contains("Dana"));
}
