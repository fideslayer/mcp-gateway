use reqwest::Client;

use crate::config::Config;

use super::types::AuthServicePrincipal;
pub use super::types::{Authenticator, Principal};

impl Authenticator {
    pub fn from_config(config: &Config, client: Client) -> Self {
        Self {
            auth_service_url: config.auth_service_url.clone(),
            auth_service_api_key: config.auth_service_api_key.clone(),
            required_scope: config.required_scope.clone(),
            metadata_url: config.resource_metadata_url.clone(),
            client,
        }
    }

    pub async fn validate(&self, headers: &http::HeaderMap) -> Result<Principal, &'static str> {
        let authorization = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("Bearer "))
            .ok_or("missing bearer token")?;
        let response = self
            .client
            .post(format!(
                "{}/v1/verify",
                self.auth_service_url.trim_end_matches('/')
            ))
            .header("authorization", authorization)
            .header("x-auth-service-key", &self.auth_service_api_key)
            .send()
            .await
            .map_err(|_| "authentication service unavailable")?;
        if !response.status().is_success() {
            return Err("token rejected");
        }
        let principal = response
            .json::<AuthServicePrincipal>()
            .await
            .map_err(|_| "authentication service unavailable")?;
        Self::principal_from_verified_response(principal, headers, &self.required_scope)
    }

    pub(super) fn principal_from_verified_response(
        verified: AuthServicePrincipal,
        headers: &http::HeaderMap,
        required_scope: &str,
    ) -> Result<Principal, &'static str> {
        if verified.user_id.trim().is_empty() {
            return Err("token subject missing");
        }
        if !verified.scopes.iter().any(|scope| scope == required_scope) {
            return Err("required scope missing");
        }
        let workspace_id = headers
            .get("x-fideslayer-workspace-id")
            .and_then(|value| value.to_str().ok())
            .filter(|value| is_safe_id(value))
            .map(str::to_owned)
            .or_else(|| sole_workspace_id(&verified.workspace_ids))
            .ok_or("workspace selection required")?;
        if !verified.workspace_ids.iter().any(|id| id == &workspace_id) {
            return Err("workspace access denied");
        }
        Ok(Principal {
            subject: verified.user_id,
            workspace_id,
            scopes: verified.scopes,
        })
    }
}

fn sole_workspace_id(workspace_ids: &[String]) -> Option<String> {
    match workspace_ids {
        [workspace_id] if is_safe_id(workspace_id) => Some(workspace_id.clone()),
        _ => None,
    }
}

fn is_safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'@')
        })
}

#[cfg(test)]
mod validator_tests;
