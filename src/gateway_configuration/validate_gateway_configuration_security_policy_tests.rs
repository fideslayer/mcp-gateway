use super::validate_gateway_configuration_security_policy;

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
