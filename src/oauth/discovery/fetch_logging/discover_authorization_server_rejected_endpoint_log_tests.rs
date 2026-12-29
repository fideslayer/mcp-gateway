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
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(!logs.contains("keycloak.internal"), "{logs}");
}
/// The token endpoint is missing. Without a length header the body ends at the closed socket.
const MISSING_TOKEN_ENDPOINT: &str = "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{\"authorization_endpoint\":\"https://idp.example/auth\"}";

/// The token endpoint uses a scheme that is neither HTTP nor HTTPS.
const NON_HTTP_SCHEME: &str = "HTTP/1.1 200 OK\r\nconnection: close\r\n\r\n{\"authorization_endpoint\":\"https://idp.example/auth\",\"token_endpoint\":\"ftp://idp.example/token\"}";

#[tokio::test]
async fn a_missing_endpoint_returns_none_and_logs_the_rule_with_the_issuer_host() {
    let (base, _seen) = raw_idp(MISSING_TOKEN_ENDPOINT);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("HTTPS or loopback HTTP"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(!logs.contains("idp.example"), "{logs}");
}

#[tokio::test]
async fn a_non_http_scheme_returns_none_and_logs_the_rule_with_the_issuer_host() {
    let (base, _seen) = raw_idp(NON_HTTP_SCHEME);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("HTTPS or loopback HTTP"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(!logs.contains("ftp://"), "{logs}");
    assert!(!logs.contains("idp.example"), "{logs}");
}
