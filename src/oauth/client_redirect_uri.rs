use reqwest::Url;

/// Exact strings only. claude.ai custom connectors register these callbacks.
const CLAUDE_CALLBACK_URIS: [&str; 2] = [
    "https://claude.ai/api/mcp/auth_callback",
    "https://claude.com/api/mcp/auth_callback",
];

/// Plain loopback http, or one of the exact Claude connector callbacks.
pub(crate) fn is_allowed_client_redirect_uri(value: &str) -> bool {
    CLAUDE_CALLBACK_URIS.contains(&value) || is_loopback_redirect_uri(value)
}

/// Plain http to 127.0.0.1, [::1] or localhost, any port. No userinfo, no fragment.
fn is_loopback_redirect_uri(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
        return false;
    };
    url.scheme() == "http"
        && matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}
