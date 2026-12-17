use super::validate_gateway_configuration_security_policy;

#[test]
fn validation_allows_loopback_http_authorization_server_only_when_explicitly_enabled() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "http://127.0.0.1:5173",
        "http://127.0.0.1:8080/mcp",
        true,
        false,
    );
    assert!(result.is_ok());

    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "http://127.0.0.1:5173",
        "http://127.0.0.1:8080/mcp",
        false,
        false,
    );
    assert!(result.is_err());
}

#[test]
fn validation_allows_non_loopback_http_authorization_server_only_with_insecure_opt_in() {
    let validate = |insecure| {
        validate_gateway_configuration_security_policy::validate(
            true,
            "http://auth-service:8788",
            "http://auth.internal:8788",
            "https://mcp.internal",
            false,
            insecure,
        )
    };
    assert!(validate(true).is_ok());
    assert!(validate(false).is_err());
}

#[test]
fn insecure_opt_in_does_not_relax_the_resource_uri() {
    let result = validate_gateway_configuration_security_policy::validate(
        true,
        "http://auth-service:8788",
        "http://auth.internal:8788",
        "http://mcp.internal/mcp",
        false,
        true,
    );
    assert!(result.is_err());
}

#[test]
fn validation_rejects_disabled_authentication_even_on_loopback() {
    let result = validate_gateway_configuration_security_policy::validate(
        false,
        "http://auth-service:8788",
        "https://issuer.example/",
        "http://127.0.0.1:8080/mcp",
        true,
        false,
    );

    assert!(result.is_err());
}
