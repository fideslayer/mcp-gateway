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
            log_rejected_verification(&response);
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
}

/// Logs which hop answered a rejected verify call. Never logs the token, the key or the body.
fn log_rejected_verification(response: &reqwest::Response) {
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("-")
            .to_owned()
    };
    // Resolve against the request URL, then drop the query so no secret leaks.
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| response.url().join(value).ok())
        .map(|url| {
            format!(
                "{}://{}{}",
                url.scheme(),
                url.host_str().unwrap_or("-"),
                url.path()
            )
        })
        .unwrap_or_else(|| "-".to_owned());
    tracing::warn!(
        status = response.status().as_u16(),
        location = %location,
        server = %header("server"),
        via = %header("via"),
        auth_service_host = response.url().host_str().unwrap_or("-"),
        "auth service rejected token verification"
    );
}
