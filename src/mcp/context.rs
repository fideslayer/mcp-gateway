use std::time::{SystemTime, UNIX_EPOCH};

use rand::{Rng, distr::Alphanumeric};
use thiserror::Error;

mod headers;

const VERSION: &str = "v1";

pub(crate) struct DownstreamContext {
    secret: String,
    subject: String,
    workspace_id: String,
    issued_at: u64,
    nonce: String,
}

#[derive(Debug, Error)]
pub(crate) enum ContextError {
    #[error("system clock is before the Unix epoch")]
    Clock,
    #[error("invalid downstream context header")]
    Header(#[from] http::header::InvalidHeaderValue),
    #[error("invalid downstream HMAC key")]
    SigningKey,
}

impl DownstreamContext {
    pub(crate) fn new(
        secret: &str,
        subject: &str,
        workspace_id: &str,
    ) -> Result<Self, ContextError> {
        let issued_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ContextError::Clock)?
            .as_secs();
        let nonce = rand::rng()
            .sample_iter(Alphanumeric)
            .take(32)
            .map(char::from)
            .collect::<String>();
        Ok(Self::from_parts(
            secret,
            subject,
            workspace_id,
            issued_at,
            &nonce,
        ))
    }

    #[cfg(test)]
    pub(super) fn with_parts(
        secret: &str,
        subject: &str,
        workspace_id: &str,
        issued_at: u64,
        nonce: &str,
    ) -> Self {
        Self::from_parts(secret, subject, workspace_id, issued_at, nonce)
    }

    fn from_parts(
        secret: &str,
        subject: &str,
        workspace_id: &str,
        issued_at: u64,
        nonce: &str,
    ) -> Self {
        Self {
            secret: secret.into(),
            subject: subject.into(),
            workspace_id: workspace_id.into(),
            issued_at,
            nonce: nonce.into(),
        }
    }
}
