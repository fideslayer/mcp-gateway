use axum::response::Response;
use reqwest::Url;

use super::{browser_error_page::invalid_request_page, found_redirect::found_redirect};

/// RFC 6749 4.1.2.1: the client's redirect_uri is valid, so the error goes back to the client.
pub(super) fn error_redirect(
    client_redirect_uri: &str,
    client_state: Option<&str>,
    error: &str,
) -> Response {
    let Ok(mut client_url) = Url::parse(client_redirect_uri) else {
        return invalid_request_page();
    };
    client_url.query_pairs_mut().append_pair("error", error);
    if let Some(client_state) = client_state {
        client_url
            .query_pairs_mut()
            .append_pair("state", client_state);
    }
    found_redirect(client_url.as_str())
}
