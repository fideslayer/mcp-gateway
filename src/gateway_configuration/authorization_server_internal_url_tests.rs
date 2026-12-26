use super::authorization_server_internal_url::from_configured_value;

#[test]
fn blank_or_missing_means_not_configured() {
    assert_eq!(from_configured_value(None).unwrap(), None);
    assert_eq!(from_configured_value(Some("  ".into())).unwrap(), None);
}

#[test]
fn accepts_plain_http_service_addresses_and_trims_the_trailing_slash() {
    assert_eq!(
        from_configured_value(Some("http://keycloak:8080/auth/realms/fideslayer/".into())).unwrap(),
        Some("http://keycloak:8080/auth/realms/fideslayer".into())
    );
}

#[test]
fn rejects_a_value_that_is_not_an_http_url() {
    assert!(from_configured_value(Some("keycloak:8080".into())).is_err());
    assert!(from_configured_value(Some("ftp://keycloak/realm".into())).is_err());
}

#[test]
fn rejects_a_query_fragment_or_userinfo() {
    assert!(from_configured_value(Some("http://keycloak:8080/realm?x=1".into())).is_err());
    assert!(from_configured_value(Some("http://keycloak:8080/realm#frag".into())).is_err());
    assert!(from_configured_value(Some("http://user@keycloak:8080/realm".into())).is_err());
}
