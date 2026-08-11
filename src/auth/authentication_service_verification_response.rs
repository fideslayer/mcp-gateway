use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct AuthenticationServiceVerificationResponse {
    pub(super) user_id: String,
    #[serde(default)]
    pub(super) workspace_ids: Vec<String>,
    #[serde(default)]
    pub(super) scopes: Vec<String>,
}
