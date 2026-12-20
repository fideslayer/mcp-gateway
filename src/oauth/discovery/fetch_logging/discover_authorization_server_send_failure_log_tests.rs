use super::discovery_log_test_support::{discover_logged, raw_idp};
use crate::oauth::oauth_discovery_test_support::UNREACHABLE_AUTH_SERVICE;
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

/// Declares 500 bytes and sends only the first few, then closes the socket.
const TRUNCATED: &str =
    "HTTP/1.1 200 OK\r\ncontent-length: 500\r\nconnection: close\r\n\r\n{\"auth";

#[tokio::test]
async fn a_failed_send_returns_none_and_logs_only_the_host_and_error_kind() {
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, UNREACHABLE_AUTH_SERVICE);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(logs.contains("reason=connect"), "{logs}");
    assert!(!logs.contains("127.0.0.1:1"), "{logs}");
    assert!(!logs.contains("well-known"), "{logs}");
}

#[tokio::test]
async fn a_body_read_failure_returns_none_and_logs_one_warning() {
    let (base, _seen) = raw_idp(TRUNCATED);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("could not be read"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
}
