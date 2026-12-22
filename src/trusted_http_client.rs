/// Credentials belong only to configured services, never their redirect targets.
pub(crate) fn build() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

/// A short static name for a transport error. Log this and never the error itself:
/// its `Display` text can contain the full request URL.
pub(crate) fn transport_error_kind(error: &reqwest::Error) -> &'static str {
    if error.is_timeout() {
        "timeout"
    } else if error.is_connect() {
        "connect"
    } else if error.is_body() {
        "body"
    } else if error.is_decode() {
        "decode"
    } else if error.is_builder() {
        "builder"
    } else if error.is_request() {
        "request"
    } else {
        "other"
    }
}

#[cfg(test)]
#[path = "trusted_http_client_tests.rs"]
mod tests;
