use axum::http::{Method, StatusCode};

mod message;
mod page;

pub(super) use page::page;

// `ErrorResponse`, generated from the pinned Registry contract.
include!(concat!(env!("OUT_DIR"), "/error_response.rs"));

/// A request the gateway itself refused or failed before it wrote a body.
#[derive(Clone, Copy)]
pub(super) enum GatewayError {
    BadRequest,
    /// Holds the fixed reason label of the sign-in check.
    NotSignedIn(&'static str),
    Forbidden,
    UnknownAddress,
    WrongMethod(&'static str),
    NotAcceptable,
    TooLarge,
    UnsupportedType,
    OtherRefusal,
    ServerFault,
}

impl GatewayError {
    /// `None` when the status is not an error.
    pub(super) fn of(
        status: StatusCode,
        method: &Method,
        reason: Option<&'static str>,
    ) -> Option<Self> {
        Some(match status {
            StatusCode::BAD_REQUEST => Self::BadRequest,
            StatusCode::UNAUTHORIZED => Self::NotSignedIn(reason.unwrap_or_default()),
            StatusCode::FORBIDDEN => Self::Forbidden,
            StatusCode::NOT_FOUND => Self::UnknownAddress,
            StatusCode::METHOD_NOT_ALLOWED => Self::WrongMethod(known_name(method)),
            StatusCode::NOT_ACCEPTABLE => Self::NotAcceptable,
            StatusCode::PAYLOAD_TOO_LARGE => Self::TooLarge,
            StatusCode::UNSUPPORTED_MEDIA_TYPE => Self::UnsupportedType,
            status if status.is_client_error() => Self::OtherRefusal,
            status if status.is_server_error() => Self::ServerFault,
            _ => return None,
        })
    }

    pub(super) fn response(self, trace_id: String) -> ErrorResponse {
        ErrorResponse {
            error: self.message(),
            trace_id,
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
