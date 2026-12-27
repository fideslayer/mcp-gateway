use crate::error_reply::SignInFailure;
use reqwest::Client;

use crate::gateway_configuration::GatewayConfiguration;
use crate::trusted_http_client::transport_error_kind;

use super::log_rejected_verification::{log_auth_call_failure, log_rejected_verification};
use crate::auth::{
    AuthenticatedMcpPrincipal,
    verification::{
        AuthenticationServiceVerificationResponse, THIRD_PARTY_MCP_CLIENT_LABEL, VerifiedProfile,
    },
};

#[derive(Clone)]
pub struct McpBearerTokenValidator {
    pub(in crate::auth) auth_service_url: String,
    pub(in crate::auth) auth_service_api_key: String,
    pub(in crate::auth) required_scope: String,
    pub(in crate::auth) metadata_url: String,
    pub(in crate::auth) client: Client,
}

impl McpBearerTokenValidator {
    /// The client name is a fixed label: a dynamically registered client picks its own `client_name`.
    pub(in crate::auth) fn profile_from_verification_response(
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
    ) -> Result<(AuthenticatedMcpPrincipal, VerifiedProfile), SignInFailure> {
        let authorization = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("Bearer "))
            .ok_or(SignInFailure::MissingBearerToken)?;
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
                    log_auth_call_failure("verify", Some(transport_error_kind(error)), None);
                })
                .map_err(|_| SignInFailure::AuthServiceUnavailable)?;
        if !response.status().is_success() {
            log_rejected_verification(&response);
            return Err(SignInFailure::TokenRejected);
        }
        let status = response.status();
        let verified_principal = response
            .json::<AuthenticationServiceVerificationResponse>()
            .await
            .inspect_err(|error| {
                log_auth_call_failure(
                    "verify",
                    Some(transport_error_kind(error)),
                    Some(status.as_u16()),
                );
            })
            .map_err(|_| SignInFailure::AuthServiceUnavailable)?;
        let profile = Self::profile_from_verification_response(&verified_principal);
        let principal = Self::authenticated_principal_from_verification_response(
            verified_principal,
            headers,
            &self.required_scope,
        )?;
        Ok((principal, profile))
    }
}
