use super::{
    super::discover_authorization_server::DiscoveredEndpoints, parse_openid_configuration,
};

#[test]
fn parses_both_endpoints_from_the_discovery_document() {
    let body = br#"{"issuer":"https://idp.example/","authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token"}"#;

    assert_eq!(
        parse_openid_configuration(body),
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

    assert_eq!(parse_openid_configuration(missing_token), None);
    assert_eq!(parse_openid_configuration(relative), None);
    assert_eq!(parse_openid_configuration(b"not json"), None);
}

#[test]
fn reads_the_revocation_endpoint_when_the_document_has_one() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"https://idp.example/oauth/revoke"}"#;

    assert_eq!(
        parse_openid_configuration(body)
            .unwrap()
            .revocation_endpoint,
        Some("https://idp.example/oauth/revoke".into())
    );
}

#[test]
fn ignores_a_relative_revocation_endpoint() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"/revoke"}"#;

    let found = parse_openid_configuration(body).unwrap();
    assert_eq!(found.revocation_endpoint, None);
}

#[test]
fn ignores_a_plain_http_revocation_endpoint_on_a_remote_host() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token","revocation_endpoint":"http://idp.example/revoke"}"#;

    assert_eq!(
        parse_openid_configuration(body)
            .unwrap()
            .revocation_endpoint,
        None
    );
}

#[test]
fn rejects_a_plain_http_authorization_endpoint_on_a_remote_host() {
    let body = br#"{"authorization_endpoint":"http://idp.example/authorize","token_endpoint":"https://idp.example/oauth/token"}"#;

    assert_eq!(parse_openid_configuration(body), None);
}

#[test]
fn rejects_a_plain_http_token_endpoint_on_a_remote_host() {
    let body = br#"{"authorization_endpoint":"https://idp.example/authorize","token_endpoint":"http://idp.example/oauth/token"}"#;

    assert_eq!(parse_openid_configuration(body), None);
}

#[test]
fn accepts_plain_http_endpoints_on_loopback_hosts() {
    let body = br#"{"authorization_endpoint":"http://localhost:8080/authorize","token_endpoint":"http://[::1]:8080/oauth/token"}"#;

    assert_eq!(
        parse_openid_configuration(body),
        Some(DiscoveredEndpoints {
            authorization_endpoint: "http://localhost:8080/authorize".into(),
            token_endpoint: "http://[::1]:8080/oauth/token".into(),
            revocation_endpoint: None,
        })
    );
}
