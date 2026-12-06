use reqwest::Url;

/// Plain http to 127.0.0.1, [::1] or localhost, any port. No userinfo, no fragment.
pub(crate) fn is_loopback_redirect_uri(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
        return false;
    };
    url.scheme() == "http"
        && matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}
