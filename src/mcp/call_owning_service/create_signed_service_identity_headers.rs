use hmac::{Hmac, Mac};
use http::{HeaderMap, HeaderValue};
use sha2::Sha256;

use super::create_service_identity_assertion::{
    ServiceIdentityAssertion, ServiceIdentityAssertionError, VERSION,
};

type HmacSha256 = Hmac<Sha256>;

impl ServiceIdentityAssertion {
    pub(crate) fn signed_headers(&self) -> Result<HeaderMap, ServiceIdentityAssertionError> {
        let payload = format!(
            "{VERSION}\n{}\n{}\n{}\n{}",
            self.subject, self.workspace_id, self.issued_at, self.nonce
        );
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|_| ServiceIdentityAssertionError::SigningKey)?;
        mac.update(payload.as_bytes());
        let signature = format!("{:x}", mac.finalize().into_bytes());
        let mut headers = HeaderMap::new();
        for (name, value) in [
            ("x-fideslayer-context-version", VERSION.into()),
            ("x-fideslayer-context-sub", self.subject.clone()),
            (
                "x-fideslayer-context-workspace-id",
                self.workspace_id.clone(),
            ),
            ("x-fideslayer-context-issued-at", self.issued_at.to_string()),
            ("x-fideslayer-context-nonce", self.nonce.clone()),
            ("x-fideslayer-context-signature", signature),
        ] {
            headers.insert(name, HeaderValue::from_str(&value)?);
        }
        Ok(headers)
    }
}
