use hmac::{Hmac, KeyInit, Mac};
use http::{HeaderMap, HeaderValue};
use sha2::Sha256;

use crate::auth::VerifiedProfile;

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
    /// When the verified token has a name or the client label, the payload also ends with
    /// `\n{name}\n{client_name}` (both percent-encoded; an absent one is empty) and the headers
    /// `x-fideslayer-context-name` and `-client-name` are sent as sensitive values. The name comes
    /// only from token verification. The signature is a lowercase hexadecimal HMAC-SHA256 value.
    pub(crate) fn signed_headers(&self) -> Result<HeaderMap, ServiceIdentityAssertionError> {
        let mut payload = format!(
            "{VERSION}\n{}\n{}\n{}\n{}\n{CHANNEL}\n{CREDENTIAL_TYPE}\n{NO_CLIENT}",
            self.subject, self.workspace_id, self.issued_at, self.nonce
        );
        // Names join the signed payload only when the gateway has one, as the Registry expects.
        let names = self.profile.encoded_names();
        if let Some((name, client_name)) = &names {
            payload = format!("{payload}\n{name}\n{client_name}");
        }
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
        if let Some((name, client_name)) = names {
            for (header, value) in [
                ("x-fideslayer-context-name", name),
                ("x-fideslayer-context-client-name", client_name),
            ] {
                let mut value = HeaderValue::from_str(&value)?;
                value.set_sensitive(true);
                headers.insert(header, value);
            }
        }
        Ok(headers)
    }
}

/// Signs the owning-service context for the selected workspace. Without a workspace, no context is sent.
pub(crate) fn signed_context_headers(
    secret: &str,
    subject: &str,
    workspace_id: Option<&str>,
    extensions: &http::Extensions,
) -> Result<HeaderMap, ServiceIdentityAssertionError> {
    let Some(workspace_id) = workspace_id else {
        return Ok(HeaderMap::new());
    };
    // Only the token verification writes this extension; tool arguments and client headers cannot.
    let profile = extensions
        .get::<VerifiedProfile>()
        .cloned()
        .unwrap_or_else(|| {
            tracing::warn!("no verified profile on the request, so the context has no names");
            VerifiedProfile::default()
        });
    ServiceIdentityAssertion::new(secret, subject, workspace_id, profile)?.signed_headers()
}
