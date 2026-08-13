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
}
