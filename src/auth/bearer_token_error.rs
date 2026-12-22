use crate::{
    auth_service_outage::{AuthServiceOutage, DEFAULT_RETRY_AFTER_SECS, log_auth_service_outage},
    trusted_http_client::transport_error_kind,
};

/// `Rejected` is the caller's failure (401). `ServiceUnavailable` is ours (503), with the
/// Retry-After seconds to send.
#[derive(Debug, PartialEq, Eq)]
pub enum BearerTokenError {
    Rejected(&'static str),
    ServiceUnavailable(u64),
}

impl From<&'static str> for BearerTokenError {
    fn from(message: &'static str) -> Self {
        Self::Rejected(message)
    }
}

/// Logs the outage once, then names it for the caller.
fn service_unavailable(outage: AuthServiceOutage) -> BearerTokenError {
    log_auth_service_outage("verify", outage, &tracing::Span::current());
    BearerTokenError::ServiceUnavailable(DEFAULT_RETRY_AFTER_SECS)
}

pub(super) fn send_failed(error: &reqwest::Error) -> BearerTokenError {
    service_unavailable(AuthServiceOutage::Transport(transport_error_kind(error)))
}

pub(super) fn reply_unreadable(error: &reqwest::Error) -> BearerTokenError {
    service_unavailable(AuthServiceOutage::Unreadable(transport_error_kind(error)))
}
