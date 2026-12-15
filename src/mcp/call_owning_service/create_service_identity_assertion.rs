use std::time::{SystemTime, UNIX_EPOCH};

use rand::{Rng, distr::Alphanumeric};
use thiserror::Error;

use crate::auth::VerifiedProfile;

/// Context version the Registry verifies with channel, credential type and client facts.
pub(super) const VERSION: &str = "v2";
/// Every owning-service call comes from an MCP client over OAuth, so the channel and credential are fixed.
pub(super) const CHANNEL: &str = "mcp";
pub(super) const CREDENTIAL_TYPE: &str = "mcp_oauth";
/// The gateway does not know the OAuth client id, so the client fact is the Registry's "no client" value.
pub(super) const NO_CLIENT: &str = "-";

pub(crate) struct ServiceIdentityAssertion {
    pub(super) secret: String,
    pub(super) subject: String,
    pub(super) workspace_id: String,
    pub(super) issued_at: u64,
    pub(super) nonce: String,
    pub(super) profile: VerifiedProfile,
}

#[derive(Debug, Error)]
pub(crate) enum ServiceIdentityAssertionError {
    #[error("system clock is before the Unix epoch")]
    Clock,
    #[error("invalid downstream context header")]
    Header(#[from] http::header::InvalidHeaderValue),
    #[error("invalid downstream HMAC key")]
    SigningKey,
}

impl ServiceIdentityAssertion {
    pub(crate) fn new(
        secret: &str,
        subject: &str,
        workspace_id: &str,
        profile: &VerifiedProfile,
    ) -> Result<Self, ServiceIdentityAssertionError> {
        let issued_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| ServiceIdentityAssertionError::Clock)?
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
            profile.clone(),
        ))
    }

    #[cfg(test)]
    pub(super) fn with_parts(
        secret: &str,
        subject: &str,
        workspace_id: &str,
        issued_at: u64,
        nonce: &str,
        profile: VerifiedProfile,
    ) -> Self {
        Self::from_parts(secret, subject, workspace_id, issued_at, nonce, profile)
    }

    fn from_parts(
        secret: &str,
        subject: &str,
        workspace_id: &str,
        issued_at: u64,
        nonce: &str,
        profile: VerifiedProfile,
    ) -> Self {
        Self {
            secret: secret.into(),
            subject: subject.into(),
            workspace_id: workspace_id.into(),
            issued_at,
            nonce: nonce.into(),
            profile,
        }
    }
}
