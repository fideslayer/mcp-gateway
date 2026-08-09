use reqwest::Client;
use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct Principal {
    pub subject: String,
    pub workspace_id: String,
    pub scopes: Vec<String>,
}

#[derive(Clone)]
pub struct Authenticator {
    pub(super) auth_service_url: String,
    pub(super) auth_service_api_key: String,
    pub(super) required_scope: String,
    pub(super) metadata_url: String,
    pub(super) client: Client,
}

#[derive(Debug, Deserialize)]
pub(super) struct AuthServicePrincipal {
    pub(super) user_id: String,
    #[serde(default)]
    pub(super) workspace_ids: Vec<String>,
    #[serde(default)]
    pub(super) scopes: Vec<String>,
}
