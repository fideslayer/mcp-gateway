use std::time::Duration;

/// Longest wait for one whole exchange, response body included. The slowest owning-service
/// call seen in request logs is a run listing at about 39 s, and it grows with the data.
/// Stays below the 300 s platform request limit, so the caller still gets an answer.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// Credentials belong only to configured services, never their redirect targets.
pub(crate) fn build() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(REQUEST_TIMEOUT)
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
