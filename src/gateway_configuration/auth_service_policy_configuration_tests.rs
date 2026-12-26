use std::collections::BTreeMap;

use super::GatewayConfiguration;

#[test]
fn config_preserves_auth_service_policy() {
    let config = GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        authorization_server_internal_url: None,
        required_scope: "fideslayer:read".into(),
        write_scope: "fideslayer:write".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        allowed_origins: vec!["https://mcp.example".into()],
        service_base_urls: BTreeMap::new(),
        posthog: None,
        oauth_client_id: None,
        approval_page_url: None,
        allow_insecure_authorization_server: false,
        oauth_authorize_url: None,
        oauth_token_url: None,
        oauth_revocation_url: None,
        oauth_send_audience: true,
    };
    assert!(config.require_auth);
}
