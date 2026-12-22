use http::{HeaderMap, StatusCode};
use reqwest::Client;

use crate::{
    auth_service_outage::{AUTH_SERVICE_TIMEOUT, retry_after_secs},
    gateway_configuration::GatewayConfiguration,
};

pub use super::bearer_token_error::BearerTokenError;
use super::{
    AuthenticatedMcpPrincipal,
    authentication_service_verification_response::{
        AuthenticationServiceVerificationResponse, THIRD_PARTY_MCP_CLIENT_LABEL, VerifiedProfile,
    },
    bearer_token_error::{reply_unreadable, send_failed},
    log_unusable_verification::log_unusable_verification,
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
    ) -> Result<(AuthenticatedMcpPrincipal, VerifiedProfile), BearerTokenError> {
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
            .timeout(AUTH_SERVICE_TIMEOUT)
            .header("authorization", authorization)
            .header("x-auth-service-key", &self.auth_service_api_key)
            // Google Frontend answers 411 Length Required to a bodyless HTTP/1.1 POST.
            .header(http::header::CONTENT_LENGTH, "0")
            .headers(trace_headers)
            .send()
            .await
            .map_err(|error| send_failed(&error))?;
        // The only refusals. Any other status but 200 is our fault, never the caller's.
        let refused = matches!(
            response.status(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        );
        if refused || response.status() != StatusCode::OK {
            log_unusable_verification(&response, refused);
            return Err(match refused {
                true => BearerTokenError::Rejected("token rejected"),
                false => BearerTokenError::ServiceUnavailable(retry_after_secs(response.headers())),
            });
        }
        let verified_principal = response
            .json::<AuthenticationServiceVerificationResponse>()
            .await
            .map_err(|error| reply_unreadable(&error))?;
        let profile = Self::profile_from_verification_response(&verified_principal);
        let principal = Self::authenticated_principal_from_verification_response(
            verified_principal,
            headers,
            &self.required_scope,
        )?;
        Ok((principal, profile))
    }
}
