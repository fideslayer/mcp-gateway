use super::client_redirect_uri::is_allowed_client_redirect_uri;

#[test]
fn accepts_loopback_redirects_on_any_port() {
    for uri in [
        "http://127.0.0.1:33418/callback",
        "http://localhost/callback",
        "http://localhost:1/x",
        "http://[::1]:33418/callback",
        "http://[::1]/callback",
    ] {
        assert!(
            is_allowed_client_redirect_uri(uri),
            "{uri} should be accepted"
        );
    }
}

#[test]
fn accepts_the_claude_connector_callbacks() {
    for uri in [
        "https://claude.ai/api/mcp/auth_callback",
        "https://claude.com/api/mcp/auth_callback",
    ] {
        assert!(
            is_allowed_client_redirect_uri(uri),
            "{uri} should be accepted"
        );
    }
}

#[test]
fn rejects_anything_that_is_not_plain_loopback_http() {
    for uri in [
        "https://localhost/callback",
        "http://evil.example/callback",
        "http://localhost.evil.example/callback",
        "http://user@localhost/callback",
        "http://user@[::1]/callback",
        "http://[::2]:33418/callback",
        "http://127.0.0.1:33418/callback#frag",
        "myapp://localhost/callback",
        "",
        "not a url",
    ] {
        assert!(
            !is_allowed_client_redirect_uri(uri),
            "{uri} should be rejected"
        );
    }
}

#[test]
fn rejects_claude_look_alikes_and_variants() {
    for uri in [
        "https://claude.ai/api/mcp/auth_callback?x=1",
        "https://claude.ai/api/mcp/auth_callback#f",
        "https://claude.ai.evil.example/api/mcp/auth_callback",
        "https://evil.example/api/mcp/auth_callback",
        "http://claude.ai/api/mcp/auth_callback",
        "https://user@claude.ai/api/mcp/auth_callback",
        "https://claude.ai/api/mcp/other",
    ] {
        assert!(
            !is_allowed_client_redirect_uri(uri),
            "{uri} should be rejected"
        );
    }
}
