use super::oauth_endpoint_override::from_configured_value;

const NAME: &str = "MCP_OAUTH_TOKEN_URL";

#[test]
fn blank_or_missing_means_not_set() {
    assert_eq!(from_configured_value(NAME, None).unwrap(), None);
    assert_eq!(from_configured_value(NAME, Some(" ".into())).unwrap(), None);
}

#[test]
fn accepts_https_and_loopback_http() {
    let https = "https://idp.example/oauth/token";
    let loopback = "http://127.0.0.1:8080/token";
    assert_eq!(
        from_configured_value(NAME, Some(https.into())).unwrap(),
        Some(https.into())
    );
    assert_eq!(
        from_configured_value(NAME, Some(loopback.into())).unwrap(),
        Some(loopback.into())
    );
}

#[test]
fn rejects_plain_http_to_a_remote_host_and_names_the_variable() {
    let error = from_configured_value(NAME, Some("http://idp.example/token".into())).unwrap_err();

    assert!(error.to_string().contains("MCP_OAUTH_TOKEN_URL"));
}

#[test]
fn rejects_a_value_that_is_not_a_url() {
    assert!(from_configured_value(NAME, Some("idp token".into())).is_err());
}
