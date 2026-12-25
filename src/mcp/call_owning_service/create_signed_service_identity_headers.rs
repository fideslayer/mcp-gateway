use hmac::{Hmac, KeyInit, Mac};
use http::{HeaderMap, HeaderValue};
use sha2::Sha256;

use super::create_service_identity_assertion::{
    CHANNEL, CREDENTIAL_TYPE, NO_CLIENT, ServiceIdentityAssertion, ServiceIdentityAssertionError,
    VERSION,
};

type HmacSha256 = Hmac<Sha256>;

impl ServiceIdentityAssertion {
    /// Builds the signed `v2` context headers sent to an owning service.
    ///
    /// The HMAC-SHA256 signature covers the canonical payload
    /// `v2\n{sub}\n{workspace_id}\n{issued_at}\n{nonce}\nmcp\nmcp_oauth\n-`:
    /// the channel is always `mcp`, the credential type is always `mcp_oauth`, and the client
    /// is `-` because the gateway does not know the OAuth client id. The headers are
    /// `x-fideslayer-context-{version,sub,workspace-id,issued-at,nonce,channel,credential-type,client,signature}`.
    /// Profile and client names are not signed, so the gateway does not send them. The signature
    /// is a lowercase hexadecimal HMAC-SHA256 value.
    pub(crate) fn signed_headers(&self) -> Result<HeaderMap, ServiceIdentityAssertionError> {
        // The Registry verifies exactly these fields. Profile names are not signed, so they are not sent.
        let payload = format!(
            "{VERSION}\n{}\n{}\n{}\n{}\n{CHANNEL}\n{CREDENTIAL_TYPE}\n{NO_CLIENT}",
            self.subject, self.workspace_id, self.issued_at, self.nonce
        );
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|_| ServiceIdentityAssertionError::SigningKey)?;
        mac.update(payload.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());
        let mut headers = HeaderMap::new();
        for (name, value) in [
            ("x-fideslayer-context-version", VERSION.to_string()),
            ("x-fideslayer-context-sub", self.subject.clone()),
            (
                "x-fideslayer-context-workspace-id",
                self.workspace_id.clone(),
            ),
            ("x-fideslayer-context-issued-at", self.issued_at.to_string()),
            ("x-fideslayer-context-nonce", self.nonce.clone()),
            ("x-fideslayer-context-channel", CHANNEL.to_string()),
            (
                "x-fideslayer-context-credential-type",
                CREDENTIAL_TYPE.to_string(),
            ),
            ("x-fideslayer-context-client", NO_CLIENT.to_string()),
            ("x-fideslayer-context-signature", signature),
        ] {
            headers.insert(name, HeaderValue::from_str(&value)?);
        }
        Ok(headers)
    }
}

/// Signs the owning-service context for the selected workspace. Without a workspace, no context is sent.
pub(crate) fn signed_context_headers(
    secret: &str,
    subject: &str,
    workspace_id: Option<&str>,
) -> Result<HeaderMap, ServiceIdentityAssertionError> {
    let Some(workspace_id) = workspace_id else {
        return Ok(HeaderMap::new());
    };
    ServiceIdentityAssertion::new(secret, subject, workspace_id)?.signed_headers()
}
