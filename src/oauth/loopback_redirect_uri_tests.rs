use super::loopback_redirect_uri::is_loopback_redirect_uri;

#[test]
fn accepts_loopback_redirects_on_any_port() {
    for uri in [
        "http://127.0.0.1:33418/callback",
        "http://localhost/callback",
        "http://localhost:1/x",
        "http://[::1]:33418/callback",
        "http://[::1]/callback",
    ] {
        assert!(is_loopback_redirect_uri(uri), "{uri} should be accepted");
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
        assert!(!is_loopback_redirect_uri(uri), "{uri} should be rejected");
    }
}
