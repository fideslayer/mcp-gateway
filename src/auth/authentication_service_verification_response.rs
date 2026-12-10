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
    /// The OAuth client's name, when Auth Service returns one.
    #[serde(default)]
    pub(super) client_name: Option<String>,
}

/// Profile names from a verified token. Carried beside the principal and signed into owning-service context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifiedProfile {
    /// The signed-in person's name.
    pub name: Option<String>,
    /// The OAuth client's name.
    pub client_name: Option<String>,
}
