use hmac::{Hmac, Mac};
use http::{HeaderMap, HeaderValue};
use sha2::Sha256;

use crate::auth::VerifiedProfile;

use super::create_service_identity_assertion::{
    CHANNEL, CREDENTIAL_TYPE, NO_CLIENT, ServiceIdentityAssertion, ServiceIdentityAssertionError,
    VERSION,
};

type HmacSha256 = Hmac<Sha256>;

impl ServiceIdentityAssertion {
    pub(crate) fn signed_headers(&self) -> Result<HeaderMap, ServiceIdentityAssertionError> {
        let base = format!(
            "{VERSION}\n{}\n{}\n{}\n{}\n{CHANNEL}\n{CREDENTIAL_TYPE}\n{NO_CLIENT}",
            self.subject, self.workspace_id, self.issued_at, self.nonce
        );
        // Names join the signed payload only when the gateway has one, so the Registry can verify both shapes.
        let names = self.encoded_names();
        let payload = match &names {
            Some((name, client_name)) => format!("{base}\n{name}\n{client_name}"),
            None => base,
        };
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|_| ServiceIdentityAssertionError::SigningKey)?;
        mac.update(payload.as_bytes());
        let signature = format!("{:x}", mac.finalize().into_bytes());
        let mut headers = HeaderMap::new();
        let mut fields = vec![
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
        ];
        if let Some((name, client_name)) = names {
            fields.push(("x-fideslayer-context-name", name));
            fields.push(("x-fideslayer-context-client-name", client_name));
        }
        for (name, value) in fields {
            headers.insert(name, HeaderValue::from_str(&value)?);
        }
        Ok(headers)
    }

    /// Percent-encodes both optional names when either is present; an absent one is sent as an empty value.
    fn encoded_names(&self) -> Option<(String, String)> {
        if self.profile.name.is_none() && self.profile.client_name.is_none() {
            return None;
        }
        Some((
            percent_encode(self.profile.name.as_deref().unwrap_or("")),
            percent_encode(self.profile.client_name.as_deref().unwrap_or("")),
        ))
    }
}

/// Encodes every byte outside the unreserved set, so the value is safe as a header and cannot break the payload lines.
fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// Signs the owning-service context for the selected workspace. Without a workspace, no context is sent.
pub(crate) fn signed_context_headers(
    secret: &str,
    subject: &str,
    workspace_id: Option<&str>,
    extensions: &http::Extensions,
) -> Result<http::HeaderMap, ServiceIdentityAssertionError> {
    let Some(workspace_id) = workspace_id else {
        return Ok(http::HeaderMap::new());
    };
    let profile = extensions
        .get::<VerifiedProfile>()
        .cloned()
        .unwrap_or_default();
    ServiceIdentityAssertion::new(secret, subject, workspace_id, &profile)?.signed_headers()
}
