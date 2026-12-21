use super::{
    super::discover_authorization_server::DiscoveredEndpoints, parse_openid_configuration,
    plain_http_remote_allowed,
};

#[test]
fn parses_both_endpoints_from_the_discovery_document() {
    let body = br#"{"issuer":"https://idp.example/","authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token"}"#;

    assert_eq!(
        parse_openid_configuration(body, false),
        Some(DiscoveredEndpoints {
            authorization_endpoint: "https://idp.example/authorize".into(),
            token_endpoint: "https://idp.example/oauth/token".into(),
            revocation_endpoint: None,
        })
    );
}

#[test]
fn rejects_a_document_missing_an_endpoint_or_with_a_relative_one() {
    let missing_token = br#"{"authorization_endpoint":"https://idp.example/authorize"}"#;
    let relative =
        br#"{"authorization_endpoint":"/authorize","token_endpoint":"https://idp.example/t"}"#;

    assert_eq!(parse_openid_configuration(missing_token, false), None);
    assert_eq!(parse_openid_configuration(relative, false), None);
    assert_eq!(parse_openid_configuration(b"not json", false), None);
}

#[test]
fn reads_the_revocation_endpoint_when_the_document_has_one() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"https://idp.example/oauth/revoke"}"#;

    assert_eq!(
        parse_openid_configuration(body, false)
            .unwrap()
            .revocation_endpoint,
        Some("https://idp.example/oauth/revoke".into())
    );
}

#[test]
fn ignores_a_relative_revocation_endpoint() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"/revoke"}"#;

    let found = parse_openid_configuration(body, false).unwrap();
    assert_eq!(found.revocation_endpoint, None);
}

#[test]
fn ignores_a_plain_http_revocation_endpoint_on_a_remote_host() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"http://idp.example/revoke"}"#;

    assert_eq!(
        parse_openid_configuration(body, false)
            .unwrap()
            .revocation_endpoint,
        None
    );
}

#[test]
fn rejects_plain_http_remote_endpoints_unless_insecure_is_allowed() {
    let body = br#"{"authorization_endpoint":"http://keycloak.internal/auth","token_endpoint":"http://keycloak.internal/token","revocation_endpoint":"http://keycloak.internal/revoke"}"#;

    assert_eq!(parse_openid_configuration(body, false), None);
    assert_eq!(
        parse_openid_configuration(body, true),
        Some(DiscoveredEndpoints {
            authorization_endpoint: "http://keycloak.internal/auth".into(),
            token_endpoint: "http://keycloak.internal/token".into(),
            revocation_endpoint: Some("http://keycloak.internal/revoke".into()),
        })
    );
}

#[test]
fn accepts_plain_http_loopback_endpoints_and_rejects_other_schemes() {
    let loopback = br#"{"authorization_endpoint":"http://localhost:8080/authorize","token_endpoint":"http://127.0.0.1:8080/token"}"#;
    let ipv6_loopback = br#"{"authorization_endpoint":"http://[::1]:8080/authorize","token_endpoint":"http://[::1]:8080/token"}"#;
    let other_scheme = br#"{"authorization_endpoint":"javascript:alert(1)","token_endpoint":"https://idp.example/t"}"#;

    assert!(parse_openid_configuration(loopback, false).is_some());
    assert!(parse_openid_configuration(ipv6_loopback, false).is_some());
    assert_eq!(parse_openid_configuration(other_scheme, true), None);
}

#[test]
fn plain_http_remote_endpoints_need_the_flag_and_an_http_issuer() {
    let http = "http://keycloak.internal:8080";
    assert!(plain_http_remote_allowed(http, true));
    assert!(!plain_http_remote_allowed("https://idp.example", true));
    assert!(!plain_http_remote_allowed(http, false));
    assert!(!plain_http_remote_allowed("https://idp.example", false));
}
