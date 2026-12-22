//! The one way to start a call to the Auth Service, so that no call drops the trace.

use http::HeaderMap;
use reqwest::{Client, RequestBuilder};

/// Starts an Auth Service POST that continues the trace of the current span.
pub(crate) fn auth_service_post(
    client: &Client,
    base_url: &str,
    api_key: &str,
    path: &str,
) -> RequestBuilder {
    let mut trace_headers = HeaderMap::new();
    crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
    client
        .post(format!("{}{path}", base_url.trim_end_matches('/')))
        .header("x-auth-service-key", api_key)
        .headers(trace_headers)
}
