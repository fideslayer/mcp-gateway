use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct AuthenticationServiceVerificationResponse {
    pub(super) user_id: String,
    #[serde(default)]
    pub(super) workspace_ids: Vec<String>,
    #[serde(default)]
    pub(super) scopes: Vec<String>,
    #[serde(default, rename = "requested_capabilities")]
    pub(super) _requested_capabilities: Vec<String>,
    #[serde(default)]
    pub(super) effective_capabilities: Vec<String>,
    #[serde(default, rename = "can_request_write")]
    pub(super) _can_request_write: bool,
    /// The signed-in person's name, when Auth Service returns one. Optional and never trusted for authorization.
    #[serde(default)]
    pub(super) name: Option<String>,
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
