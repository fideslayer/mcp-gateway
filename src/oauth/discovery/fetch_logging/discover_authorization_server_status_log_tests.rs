use super::discovery_log_test_support::{SERVER_ERROR, discover_logged, raw_idp};
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

#[tokio::test]
async fn a_non_success_status_returns_none_and_logs_the_host_and_status() {
    let (base, _seen) = raw_idp(SERVER_ERROR);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("non-success status"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(logs.contains("status=500"), "{logs}");
    assert!(!logs.contains("127.0.0.1:"), "{logs}");
    assert!(!logs.contains("well-known"), "{logs}");
}
