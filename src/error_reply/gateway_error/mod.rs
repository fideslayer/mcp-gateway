use axum::http::{Method, StatusCode};

mod json_rpc_refusal;
mod library_cause;
mod message;
mod oauth_error_code;
mod page;
mod page_message;
mod refusal_reason;

pub(crate) use json_rpc_refusal::JsonRpcRefusal;
#[cfg(test)]
pub(super) use library_cause::CAUSES;
pub(super) use library_cause::library_cause;
pub(crate) use oauth_error_code::OAuthError;
pub(super) use page::page;
pub(crate) use refusal_reason::{RefusalReason, SignInFailure};

// `ErrorResponse`, generated from the pinned Registry contract.
include!(concat!(env!("OUT_DIR"), "/error_response.rs"));

/// A request the gateway itself refused or failed before it wrote a body.
#[derive(Clone, Copy)]
pub(super) enum GatewayError {
    BadRequest,
    NotSignedIn(Option<SignInFailure>),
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
        reason: Option<RefusalReason>,
    ) -> Option<Self> {
        Some(match status {
            StatusCode::BAD_REQUEST => Self::BadRequest,
            StatusCode::UNAUTHORIZED => Self::NotSignedIn(match reason {
                Some(RefusalReason::SignIn(failure)) => Some(failure),
                Some(RefusalReason::McpBodyTooLarge) | None => None,
            }),
            StatusCode::FORBIDDEN => Self::Forbidden,
            StatusCode::NOT_FOUND => Self::UnknownAddress,
            StatusCode::METHOD_NOT_ALLOWED => Self::WrongMethod(known_name(method)),
            StatusCode::NOT_ACCEPTABLE => Self::NotAcceptable,
            StatusCode::PAYLOAD_TOO_LARGE => Self::TooLarge,
            StatusCode::UNSUPPORTED_MEDIA_TYPE => Self::UnsupportedType,
            status if status.is_client_error() => Self::OtherRefusal,
            // A sign-in we could not check says so, not just that we broke.
            StatusCode::SERVICE_UNAVAILABLE => match reason {
                Some(RefusalReason::SignIn(
                    failure @ SignInFailure::AuthServiceUnavailable { .. },
                )) => Self::NotSignedIn(Some(failure)),
                _ => Self::ServerFault,
            },
            status if status.is_server_error() => Self::ServerFault,
            _ => return None,
        })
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
