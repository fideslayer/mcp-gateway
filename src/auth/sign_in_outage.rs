use crate::{
    auth_service_outage::{AuthServiceOutage, DEFAULT_RETRY_AFTER_SECS, log_auth_service_outage},
    error_reply::SignInFailure,
    trusted_http_client::transport_error_kind,
};

/// Logs the outage once, then names it for the caller.
fn service_unavailable(outage: AuthServiceOutage) -> SignInFailure {
    log_auth_service_outage("verify", outage, &tracing::Span::current());
    SignInFailure::AuthServiceUnavailable {
        retry_after: DEFAULT_RETRY_AFTER_SECS,
    }
}

pub(super) fn send_failed(error: &reqwest::Error) -> SignInFailure {
    service_unavailable(AuthServiceOutage::Transport(transport_error_kind(error)))
}

pub(super) fn reply_unreadable(error: &reqwest::Error) -> SignInFailure {
    service_unavailable(AuthServiceOutage::Unreadable(transport_error_kind(error)))
}
