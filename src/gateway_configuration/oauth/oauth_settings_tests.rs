use super::oauth_settings::from_environment;

// Environment variables are process-wide, so this one test covers every case in order.
#[test]
fn reads_overrides_and_the_audience_switch() {
    // SAFETY: this is the only test in the crate that sets these variables.
    unsafe {
        std::env::remove_var("MCP_OAUTH_AUTHORIZE_URL");
        std::env::remove_var("MCP_OAUTH_TOKEN_URL");
        std::env::remove_var("MCP_OAUTH_REVOCATION_URL");
        std::env::remove_var("MCP_OAUTH_SEND_AUDIENCE");
    }
    let defaults = from_environment().unwrap();
    assert_eq!(defaults.authorize_url, None);
    assert_eq!(defaults.token_url, None);
    assert_eq!(defaults.revocation_url, None);
    assert!(defaults.send_audience);

    unsafe {
        std::env::set_var("MCP_OAUTH_AUTHORIZE_URL", "https://idp.example/authorize");
        std::env::set_var("MCP_OAUTH_REVOCATION_URL", "https://idp.example/revoke");
        std::env::set_var("MCP_OAUTH_SEND_AUDIENCE", "false");
    }
    let set = from_environment().unwrap();
    assert_eq!(
        set.authorize_url.as_deref(),
        Some("https://idp.example/authorize")
    );
    assert_eq!(
        set.revocation_url.as_deref(),
        Some("https://idp.example/revoke")
    );
    assert!(!set.send_audience);

    unsafe { std::env::set_var("MCP_OAUTH_SEND_AUDIENCE", "maybe") };
    assert!(from_environment().is_err());

    unsafe {
        std::env::remove_var("MCP_OAUTH_AUTHORIZE_URL");
        std::env::remove_var("MCP_OAUTH_SEND_AUDIENCE");
    }
}
