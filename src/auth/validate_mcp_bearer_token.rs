use http::HeaderMap;
use reqwest::Client;

use crate::gateway_configuration::GatewayConfiguration;

use super::{
    AuthenticatedMcpPrincipal,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

#[derive(Clone)]
pub struct McpBearerTokenValidator {
    pub(super) auth_service_url: String,
    pub(super) auth_service_api_key: String,
    pub(super) required_scope: String,
    pub(super) metadata_url: String,
    pub(super) client: Client,
}

impl McpBearerTokenValidator {
    pub fn from_config(config: &GatewayConfiguration, client: Client) -> Self {
        Self {
            auth_service_url: config.auth_service_url.clone(),
            auth_service_api_key: config.auth_service_api_key.clone(),
            required_scope: config.required_scope.clone(),
            metadata_url: config.resource_metadata_url.clone(),
            client,
        }
    }

    pub async fn validate_mcp_bearer_token(
        &self,
        headers: &http::HeaderMap,
    ) -> Result<AuthenticatedMcpPrincipal, &'static str> {
        let authorization = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("Bearer "))
            .ok_or("missing bearer token")?;
        let mut trace_headers = HeaderMap::new();
        crate::gateway_observability::inject_current_trace_context_headers(&mut trace_headers);
        let response = self
            .client
            .post(format!(
                "{}/v1/verify",
                self.auth_service_url.trim_end_matches('/')
            ))
            .header("authorization", authorization)
            .header("x-auth-service-key", &self.auth_service_api_key)
            .headers(trace_headers)
            .send()
            .await
            .map_err(|_| "authentication service unavailable")?;
        if !response.status().is_success() {
            return Err("token rejected");
        }
        let verified_principal = response
            .json::<AuthenticationServiceVerificationResponse>()
            .await
            .map_err(|_| "authentication service unavailable")?;
        Self::authenticated_principal_from_verification_response(
            verified_principal,
            headers,
            &self.required_scope,
        )
    }

    pub(super) fn authenticated_principal_from_verification_response(
        verified: AuthenticationServiceVerificationResponse,
        headers: &http::HeaderMap,
        required_scope: &str,
    ) -> Result<AuthenticatedMcpPrincipal, &'static str> {
        if verified.user_id.trim().is_empty() {
            return Err("token subject missing");
        }
        if !verified.scopes.iter().any(|scope| scope == required_scope) {
            return Err("required scope missing");
        }
        let workspace_id = headers
            .get("x-fideslayer-workspace-id")
            .and_then(|value| value.to_str().ok())
            .filter(|value| is_safe_id(value));
        if workspace_id.is_some_and(|id| !verified.workspace_ids.iter().any(|value| value == id)) {
            return Err("workspace access denied");
        }
        Ok(AuthenticatedMcpPrincipal {
            subject: verified.user_id,
            workspace_id: workspace_id.map(str::to_owned),
            workspace_ids: verified.workspace_ids,
            scopes: verified.scopes,
        })
    }
}

fn is_safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'@')
        })
}
