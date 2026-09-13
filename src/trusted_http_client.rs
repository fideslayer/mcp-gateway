/// Credentials belong only to configured services, never their redirect targets.
pub(crate) fn build() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
}

#[cfg(test)]
#[path = "trusted_http_client_tests.rs"]
mod tests;
