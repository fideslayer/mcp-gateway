use axum::http::Method;

// `ErrorResponse`, generated from the pinned Registry contract.
include!(concat!(env!("OUT_DIR"), "/error_response.rs"));

/// What a browser user reads: they cannot change the method, so it names none.
pub(super) const PAGE_MESSAGE: &str =
    "This page cannot be opened directly. Your MCP app uses this address for you.";

/// A request whose method the address does not take.
pub(super) struct WrongMethod {
    pub(super) method: &'static str,
    /// The trace id, or a random code so the log line can still be found.
    pub(super) trace_id: String,
}

impl From<&WrongMethod> for ErrorResponse {
    fn from(wrong: &WrongMethod) -> Self {
        Self {
            error: format!(
                "This address does not take {} requests. \
                 Check the request method and send it again.",
                wrong.method
            ),
            trace_id: wrong.trace_id.clone(),
        }
    }
}

/// The method as a known name: an extension method is free text.
pub(super) fn known_name(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::HEAD => "HEAD",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        Method::OPTIONS => "OPTIONS",
        _ => "such",
    }
}
