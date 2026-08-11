use std::collections::BTreeMap;

use super::GatewayConfiguration;

#[test]
fn config_can_advertise_local_resource_metadata_while_preserving_canonical_resource_uri() {
    let config = GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        allow_mutations: false,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        required_scope: "fideslayer:read".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "http://127.0.0.1:8080/.well-known/oauth-protected-resource".into(),
        service_base_urls: BTreeMap::new(),
    };
    assert_eq!(config.resource_uri, "https://mcp.example");
    assert_eq!(
        config.resource_metadata_url,
        "http://127.0.0.1:8080/.well-known/oauth-protected-resource"
    );
}

#[test]
fn config_preserves_auth_service_policy() {
    let config = GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        allow_mutations: false,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        required_scope: "fideslayer:read".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        service_base_urls: BTreeMap::new(),
    };
    assert!(config.require_auth);
    assert!(!config.allow_mutations);
}
