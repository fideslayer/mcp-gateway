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
    let uri = value
        .parse::<http::Uri>()
        .map_err(|error| GatewayConfigurationError::Invalid(variable, error.to_string()))?;
    let scheme = uri.scheme_str().ok_or_else(|| {
        GatewayConfigurationError::Invalid(variable, "must include a scheme".into())
    })?;
    let authority = uri.authority().ok_or_else(|| {
        GatewayConfigurationError::Invalid(variable, "must include an authority".into())
    })?;
    if !allow_resource_path && (uri.path() != "/" || uri.query().is_some() || value.contains('#')) {
        return Err(GatewayConfigurationError::Invalid(
            variable,
            "entries must be origins without a path or query".into(),
        ));
    }
    Ok(format!("{scheme}://{authority}"))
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
}
