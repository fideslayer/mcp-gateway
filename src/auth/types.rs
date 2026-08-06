use std::sync::Arc;

use jsonwebtoken::jwk::JwkSet;
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Principal {
    pub subject: String,
    pub workspace_id: String,
    pub scopes: Vec<String>,
}

#[derive(Clone)]
pub struct Authenticator {
    pub(super) issuer: String,
    pub(super) audience: String,
    pub(super) workspace_claim: String,
    pub(super) required_scope: String,
    pub(super) metadata_url: String,
    pub(super) keys: Arc<JwkSet>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Claims {
    pub(super) sub: String,
    pub(super) scope: Option<String>,
    #[serde(flatten)]
    pub(super) extra: serde_json::Map<String, Value>,
}
