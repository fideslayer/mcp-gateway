use super::authorization_server_internal_url::from_configured_value;

#[test]
fn blank_or_missing_means_not_configured() {
    assert_eq!(from_configured_value(None, false).unwrap(), None);
    assert_eq!(
        from_configured_value(Some("  ".into()), false).unwrap(),
        None
    );
}

#[test]
fn accepts_https_and_loopback_http_and_trims_the_trailing_slash() {
    assert_eq!(
        from_configured_value(
            Some("https://keycloak/auth/realms/fideslayer/".into()),
            false
        )
        .unwrap(),
        Some("https://keycloak/auth/realms/fideslayer".into())
    );
    assert!(from_configured_value(Some("http://localhost:8080/realm".into()), false).is_ok());
}

#[test]
fn plain_http_to_a_remote_host_needs_the_insecure_opt_in() {
    assert!(from_configured_value(Some("http://keycloak:8080/realm".into()), false).is_err());
    assert!(from_configured_value(Some("http://keycloak:8080/realm".into()), true).is_ok());
}

#[test]
fn rejects_a_value_that_is_not_an_http_url() {
    assert!(from_configured_value(Some("keycloak:8080".into()), true).is_err());
    assert!(from_configured_value(Some("ftp://keycloak/realm".into()), true).is_err());
}

#[test]
fn rejects_a_query_fragment_or_userinfo() {
    assert!(from_configured_value(Some("https://keycloak/realm?x=1".into()), false).is_err());
    assert!(from_configured_value(Some("https://keycloak/realm#frag".into()), false).is_err());
    assert!(from_configured_value(Some("https://user@keycloak/realm".into()), false).is_err());
}
