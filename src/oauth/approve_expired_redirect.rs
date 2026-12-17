use axum::response::Response;
use reqwest::Url;

use super::{browser_error_page::expired_request_page, found_redirect::found_redirect};
use crate::mcp::AppState;

/// Sends the browser to the approval page with `error=request_expired`; without that page, shows the gateway's own page.
pub(super) fn expired_request(state: &AppState) -> Response {
    let url = state
        .config
        .approval_page_url
        .as_deref()
        .and_then(|page| Url::parse(page).ok());
    let Some(mut url) = url else {
        return expired_request_page();
    };
    url.query_pairs_mut()
        .append_pair("error", "request_expired");
    found_redirect(url.as_str())
}
