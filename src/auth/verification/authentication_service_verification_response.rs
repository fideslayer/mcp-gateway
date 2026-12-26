use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(in crate::auth) struct AuthenticationServiceVerificationResponse {
    pub(in crate::auth) user_id: String,
    #[serde(default)]
    pub(in crate::auth) workspace_ids: Vec<String>,
    #[serde(default)]
    pub(in crate::auth) scopes: Vec<String>,
    #[serde(default, rename = "requested_capabilities")]
    pub(in crate::auth) _requested_capabilities: Vec<String>,
    #[serde(default)]
    pub(in crate::auth) effective_capabilities: Vec<String>,
    #[serde(default, rename = "can_request_write")]
    pub(in crate::auth) _can_request_write: bool,
    /// The signed-in person's name, when Auth Service returns one. Optional and never trusted for authorization.
    #[serde(default)]
    pub(in crate::auth) name: Option<String>,
}

/// Shown for every MCP OAuth client. Dynamic registration lets a client pick any `client_name`, so it is never trusted.
pub const THIRD_PARTY_MCP_CLIENT_LABEL: &str = "Third-party MCP client";

/// Profile names from a verified token. Carried beside the principal and signed into owning-service context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifiedProfile {
    /// The signed-in person's name.
    pub name: Option<String>,
    /// Fixed label for the OAuth client. Never the client's self-registered `client_name`.
    pub client_name: Option<String>,
}

impl VerifiedProfile {
    /// Percent-encodes both optional names when either is present; an absent one is sent as an empty value.
    pub(crate) fn encoded_names(&self) -> Option<(String, String)> {
        if self.name.is_none() && self.client_name.is_none() {
            return None;
        }
        Some((
            percent_encode(self.name.as_deref().unwrap_or("")),
            percent_encode(self.client_name.as_deref().unwrap_or("")),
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
