use super::GatewayConfigurationError;

pub(super) fn from_environment(
    resource_uri: &str,
) -> Result<Vec<String>, GatewayConfigurationError> {
    from_configured_values(
        resource_uri,
        std::env::var("MCP_ALLOWED_ORIGINS").ok().as_deref(),
    )
}

pub(super) fn from_configured_values(
    resource_uri: &str,
    configured: Option<&str>,
) -> Result<Vec<String>, GatewayConfigurationError> {
    let mut origins = vec![origin("MCP_RESOURCE_URI", resource_uri, true)?];
    for value in configured
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let origin = origin("MCP_ALLOWED_ORIGINS", value, false)?;
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    }
    Ok(origins)
}

fn origin(
    variable: &'static str,
    value: &str,
    allow_resource_path: bool,
) -> Result<String, GatewayConfigurationError> {
    let invalid = |reason: String| GatewayConfigurationError::Invalid(variable, reason);
    let url = url::Url::parse(value).map_err(|error| invalid(error.to_string()))?;
    if !allow_resource_path
        && (url.path() != "/" || url.query().is_some() || url.fragment().is_some())
    {
        return Err(invalid(
            "entries must be origins without a path, query, or fragment".into(),
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid("must not include a username or password".into()));
    }
    let origin = url.origin();
    // Opaque origins (e.g. chrome-extension://) fail startup. No option allows them.
    if !origin.is_tuple() {
        return Err(invalid("must include a scheme and host".into()));
    }
    // WHATWG serialization: lowercases scheme/host and drops default ports.
    Ok(origin.ascii_serialization())
}

#[cfg(test)]
mod tests {
    use super::origin;

    #[test]
    fn derives_an_origin_from_the_resource_uri() {
        assert_eq!(
            origin("MCP_RESOURCE_URI", "https://mcp.fideslayer.com/mcp", true).unwrap(),
            "https://mcp.fideslayer.com"
        );
    }

    #[test]
    fn drops_the_default_port_from_the_resource_uri() {
        assert_eq!(
            origin(
                "MCP_RESOURCE_URI",
                "https://mcp.fideslayer.com:443/mcp",
                true
            )
            .unwrap(),
            "https://mcp.fideslayer.com"
        );
    }

    #[test]
    fn rejects_an_origin_with_userinfo() {
        assert!(
            origin(
                "MCP_ALLOWED_ORIGINS",
                "https://u:p@app.fideslayer.com",
                false
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_an_origin_configuration_with_a_path() {
        assert!(
            origin(
                "MCP_ALLOWED_ORIGINS",
                "https://app.fideslayer.com/mcp",
                false
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_an_origin_configuration_with_a_query() {
        assert!(
            origin(
                "MCP_ALLOWED_ORIGINS",
                "https://app.fideslayer.com?tenant=main",
                false
            )
            .is_err()
        );
    }

    #[test]
    fn normalizes_default_port_and_case_like_a_browser_origin() {
        assert_eq!(
            origin(
                "MCP_ALLOWED_ORIGINS",
                "HTTPS://App.FidesLayer.com:443",
                false
            )
            .unwrap(),
            "https://app.fideslayer.com"
        );
    }

    #[test]
    fn rejects_an_origin_configuration_with_a_fragment() {
        assert!(origin("MCP_ALLOWED_ORIGINS", "https://app.fideslayer.com#x", false).is_err());
    }

    #[test]
    fn rejects_values_without_a_tuple_origin() {
        for value in [
            "app.fideslayer.com",
            "localhost:3000",
            "chrome-extension://abcdef",
            "https://app.fideslayer.com?",
            "https://app.fideslayer.com#",
            "https://u@app.fideslayer.com",
        ] {
            assert!(
                origin("MCP_ALLOWED_ORIGINS", value, false).is_err(),
                "{value}"
            );
        }
    }

    #[test]
    fn keeps_a_non_default_port_and_accepts_a_trailing_slash() {
        assert_eq!(
            origin("MCP_ALLOWED_ORIGINS", "http://localhost:3000/", false).unwrap(),
            "http://localhost:3000"
        );
    }
}
