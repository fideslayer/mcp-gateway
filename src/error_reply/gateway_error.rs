use axum::http::{Method, StatusCode};

// `ErrorResponse`, generated from the pinned Registry contract.
include!(concat!(env!("OUT_DIR"), "/error_response.rs"));

/// A request the gateway itself refused before any handler answered it.
#[derive(Clone, Copy)]
pub(super) enum GatewayError {
    UnknownAddress,
    WrongMethod(&'static str),
    TooLarge,
}

impl GatewayError {
    /// `None` for every status the gateway does not explain here.
    pub(super) fn of(status: StatusCode, method: &Method) -> Option<Self> {
        match status {
            StatusCode::NOT_FOUND => Some(Self::UnknownAddress),
            StatusCode::METHOD_NOT_ALLOWED => Some(Self::WrongMethod(known_name(method))),
            StatusCode::PAYLOAD_TOO_LARGE => Some(Self::TooLarge),
            _ => None,
        }
    }

    pub(super) fn response(self, trace_id: String) -> ErrorResponse {
        let error = match self {
            Self::UnknownAddress => {
                "Nothing is at this address. Check the address and send it again.".to_owned()
            }
            Self::WrongMethod(method) => format!(
                "This address does not take {method} requests. \
                 Check the request method and send it again."
            ),
            Self::TooLarge => "This request is too large. Send a smaller one.".to_owned(),
        };
        ErrorResponse { error, trace_id }
    }

    /// What a browser user reads: they cannot change a method or a body.
    pub(super) const fn page_message(self) -> &'static str {
        match self {
            Self::UnknownAddress => "Nothing is at this address. Go to the home page.",
            Self::WrongMethod(_) => {
                "This page cannot be opened directly. Your MCP app uses this address for you."
            }
            Self::TooLarge => "This request was too large. Go back and send less.",
        }
    }

    /// Clients and scanners often ask with GET for what is not there: that is not a warning.
    pub(super) fn is_routine(self) -> bool {
        matches!(self, Self::UnknownAddress | Self::WrongMethod("GET"))
    }
}

/// The method as a known name: an extension method is free text.
fn known_name(method: &Method) -> &'static str {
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
