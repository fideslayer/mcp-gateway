use std::collections::BTreeMap;

use super::{GatewayConfiguration, validate_gateway_configuration_security_policy};

#[test]
fn validation_rejects_disabled_authentication_even_on_loopback() {
    let result = validate_gateway_configuration_security_policy::validate(
        false,
        "http://auth-service:8788",
        "https://issuer.example/",
        "http://127.0.0.1:8080/mcp",
        true,
    );

    assert!(result.is_err());
}

#[test]
fn validation_allows_loopback_http_resource_only_when_explicitly_enabled() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "https://issuer.example/",
        "http://127.0.0.1:8080/mcp",
        true,
    );
    assert!(result.is_ok());
}

#[test]
fn validation_rejects_loopback_http_resource_without_explicit_opt_in() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "https://issuer.example/",
        "http://127.0.0.1:8080/mcp",
        false,
    );
    assert!(result.is_err());
}

#[test]
fn validation_rejects_non_loopback_http_resource_even_when_opted_in() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "https://issuer.example/",
        "http://mcp.example/mcp",
        true,
    );
    assert!(result.is_err());
}

#[test]
fn validation_allows_loopback_http_authorization_server_only_when_explicitly_enabled() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "http://127.0.0.1:5173",
        "http://127.0.0.1:8080/mcp",
        true,
    );
    assert!(result.is_ok());

    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "http://127.0.0.1:5173",
        "http://127.0.0.1:8080/mcp",
        false,
    );
    assert!(result.is_err());
}

#[test]
fn config_can_advertise_local_resource_metadata_while_preserving_canonical_resource_uri() {
    let config = GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        required_scope: "fideslayer:read".into(),
        write_scope: "fideslayer:write".into(),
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
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url: "http://auth-service:8788".into(),
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        required_scope: "fideslayer:read".into(),
        write_scope: "fideslayer:write".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        service_base_urls: BTreeMap::new(),
    };
    assert!(config.require_auth);
}
