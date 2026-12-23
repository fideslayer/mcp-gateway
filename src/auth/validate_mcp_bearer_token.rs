use reqwest::Client;

use crate::gateway_configuration::GatewayConfiguration;
use crate::trusted_http_client::transport_error_kind;

use super::{
    AuthenticatedMcpPrincipal,
    authentication_service_verification_response::{
        AuthenticationServiceVerificationResponse, THIRD_PARTY_MCP_CLIENT_LABEL, VerifiedProfile,
    },
    log_rejected_verification::log_rejected_verification,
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
    /// The client name is a fixed label: a dynamically registered client picks its own `client_name`.
    pub(super) fn profile_from_verification_response(
        response: &AuthenticationServiceVerificationResponse,
    ) -> VerifiedProfile {
        VerifiedProfile {
            name: response.name.clone(),
            client_name: Some(THIRD_PARTY_MCP_CLIENT_LABEL.to_string()),
        }
    }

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
    ) -> Result<(AuthenticatedMcpPrincipal, VerifiedProfile), &'static str> {
        let authorization = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("Bearer "))
            .ok_or("missing bearer token")?;
        let url = format!("{}/v1/verify", self.auth_service_url.trim_end_matches('/'));
        let response =
            crate::gateway_observability::request(&self.client, reqwest::Method::POST, url)
                .header("x-auth-service-key", &self.auth_service_api_key)
                .header("authorization", authorization)
                // Google Frontend answers 411 Length Required to a bodyless HTTP/1.1 POST.
                .header(http::header::CONTENT_LENGTH, "0")
                .send()
                .await
                .inspect_err(|error| {
                    tracing::error!(
                        call = "verify",
                        reason = transport_error_kind(error),
                        "auth service call failed"
                    );
                })
                .map_err(|_| "authentication service unavailable")?;
        if !response.status().is_success() {
            log_rejected_verification(&response);
            return Err("token rejected");
        }
        let status = response.status();
        let verified_principal = response
            .json::<AuthenticationServiceVerificationResponse>()
            .await
            .inspect_err(|error| {
                tracing::error!(
                    call = "verify",
                    reason = transport_error_kind(error),
                    status = status.as_u16(),
                    "auth service call failed"
                );
            })
            .map_err(|_| "authentication service unavailable")?;
        let profile = Self::profile_from_verification_response(&verified_principal);
        let principal = Self::authenticated_principal_from_verification_response(
            verified_principal,
            headers,
            &self.required_scope,
        )?;
        Ok((principal, profile))
    }
}

#[cfg(test)]
#[path = "validate_mcp_bearer_token_cause_tests.rs"]
mod cause_tests;
