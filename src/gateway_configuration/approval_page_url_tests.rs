use super::approval_page_url::from_configured_value;

#[test]
fn blank_or_missing_means_not_configured() {
    assert_eq!(from_configured_value(None).unwrap(), None);
    assert_eq!(from_configured_value(Some("  ".into())).unwrap(), None);
}

#[test]
fn accepts_https_and_loopback_http() {
    let https = "https://app.example/oauth/mcp/authorize";
    let loopback = "http://localhost:3000/oauth/mcp/authorize";
    assert_eq!(
        from_configured_value(Some(https.into())).unwrap(),
        Some(https.into())
    );
    assert_eq!(
        from_configured_value(Some(loopback.into())).unwrap(),
        Some(loopback.into())
    );
}

#[test]
fn rejects_plain_http_to_a_remote_host() {
    assert!(from_configured_value(Some("http://app.example/oauth/mcp/authorize".into())).is_err());
}

#[test]
fn rejects_a_fragment_or_userinfo() {
    assert!(from_configured_value(Some("https://app.example/x#frag".into())).is_err());
    assert!(from_configured_value(Some("https://user@app.example/x".into())).is_err());
}
