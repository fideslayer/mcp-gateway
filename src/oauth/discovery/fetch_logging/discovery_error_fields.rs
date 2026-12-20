use reqwest::{Error, Url};

/// The issuer host for logs. Never the full URL, which can carry a query.
pub(in crate::oauth::discovery) fn issuer_host_for_log(issuer: &str) -> String {
    Url::parse(issuer)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| "-".to_owned())
}

/// A short static name for a transport error. Its `Display` text can contain the full URL.
pub(in crate::oauth::discovery) fn transport_error_kind(error: &Error) -> &'static str {
    if error.is_timeout() {
        "timeout"
    } else if error.is_connect() {
        "connect"
    } else if error.is_body() {
        "body"
    } else if error.is_decode() {
        "decode"
    } else {
        "other"
    }
}
