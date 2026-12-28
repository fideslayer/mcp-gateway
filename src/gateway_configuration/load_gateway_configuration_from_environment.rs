use std::net::SocketAddr;

use super::{
    GatewayConfiguration, GatewayConfigurationError, PostHogConfiguration, allowed_origins,
    approval_page_url, authorization_server_internal_url, oauth::oauth_settings, oauth_client_id,
    read_gateway_configuration_environment, read_resource_urls_from_environment,
    read_service_base_urls_from_environment, validate_gateway_configuration_security_policy,
};

impl GatewayConfiguration {
    pub fn load_from_environment() -> Result<Self, GatewayConfigurationError> {
        let bind = std::env::var("MCP_GATEWAY_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".into())
            .parse::<SocketAddr>()
            .map_err(|error| {
                GatewayConfigurationError::Invalid("MCP_GATEWAY_BIND", error.to_string())
            })?;
        let registry_url = std::env::var("REGISTRY_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8787".into())
            .trim_end_matches('/')
            .to_owned();
        let require_auth =
            read_gateway_configuration_environment::parse_bool("MCP_REQUIRE_AUTH", true)?;
        let downstream_api_key =
            read_gateway_configuration_environment::required("MCP_DOWNSTREAM_API_KEY")?;
        let downstream_context_secret =
            read_gateway_configuration_environment::required("MCP_DOWNSTREAM_CONTEXT_SECRET")?;
        let auth_service_url = read_gateway_configuration_environment::required_if_auth(
            "AUTH_SERVICE_URL",
            require_auth,
        )?;
        let auth_service_api_key = read_gateway_configuration_environment::required_if_auth(
            "AUTH_SERVICE_API_KEY",
            require_auth,
        )?;
        let authorization_server = read_gateway_configuration_environment::required_if_auth(
            "MCP_AUTHORIZATION_SERVER",
            require_auth,
        )?;
        let required_scope =
            std::env::var("MCP_REQUIRED_SCOPE").unwrap_or_else(|_| "fideslayer:read".into());
        let write_scope =
            std::env::var("MCP_WRITE_SCOPE").unwrap_or_else(|_| "fideslayer:write".into());
        let allow_loopback_http_resource = read_gateway_configuration_environment::parse_bool(
            "MCP_ALLOW_LOOPBACK_HTTP_RESOURCE",
            false,
        )?;
        let allow_insecure_authorization_server =
            read_gateway_configuration_environment::parse_bool(
                "MCP_ALLOW_INSECURE_AUTHORIZATION_SERVER",
                false,
            )?;
        let (resource_uri, resource_metadata_url) =
            read_resource_urls_from_environment::resource_urls();
        let oauth = oauth_settings::from_environment()?;
        let allowed_origins = allowed_origins::from_environment(&resource_uri)?;
        let service_base_urls =
            read_service_base_urls_from_environment::service_base_urls(&registry_url)?;
        validate_gateway_configuration_security_policy::validate(
            require_auth,
            &auth_service_url,
            &authorization_server,
            &resource_uri,
            allow_loopback_http_resource,
            allow_insecure_authorization_server,
        )?;
        Ok(Self {
            bind,
            require_auth,
            downstream_api_key,
            downstream_context_secret,
            auth_service_url,
            auth_service_api_key,
            authorization_server,
            authorization_server_internal_url:
                authorization_server_internal_url::from_configured_value(
                    read_gateway_configuration_environment::optional(
                        "MCP_AUTHORIZATION_SERVER_INTERNAL_URL",
                    )?,
                    allow_insecure_authorization_server,
                )?,
            required_scope,
            write_scope,
            resource_uri,
            resource_metadata_url,
            allowed_origins,
            service_base_urls,
            posthog: PostHogConfiguration::from_environment(allow_loopback_http_resource)?,
            oauth_client_id: oauth_client_id::from_configured_value(
                std::env::var("MCP_OAUTH_CLIENT_ID").ok(),
            ),
            approval_page_url: approval_page_url::from_configured_value(
                std::env::var("MCP_APPROVAL_PAGE_URL").ok(),
            )?,
            allow_insecure_authorization_server,
            oauth_authorize_url: oauth.authorize_url,
            oauth_token_url: oauth.token_url,
            oauth_revocation_url: oauth.revocation_url,
            oauth_send_audience: oauth.send_audience,
        })
    }
}
