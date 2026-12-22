use super::discovery_log_test_support::{discover_logged, raw_idp};
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

const REMOTE_PLAIN_HTTP: &str = "HTTP/1.1 200 OK\r\ncontent-length: 108\r\nconnection: close\r\n\r\n{\"authorization_endpoint\":\"http://keycloak.internal/auth\",\"token_endpoint\":\"http://keycloak.internal/token\"}";

#[tokio::test]
async fn a_rejected_endpoint_returns_none_and_logs_the_scheme_rule() {
    let (base, _seen) = raw_idp(REMOTE_PLAIN_HTTP);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("HTTPS or loopback HTTP"), "{logs}");
    assert!(
        logs.contains("MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER"),
        "{logs}"
    );
    assert!(!logs.contains("keycloak.internal"), "{logs}");
}
