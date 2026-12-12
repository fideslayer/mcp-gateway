use std::collections::BTreeMap;

use super::GatewayConfigurationError;

pub(super) fn service_base_urls(
    registry_url: &str,
) -> Result<BTreeMap<String, String>, GatewayConfigurationError> {
    let raw = std::env::var("MCP_OPENAPI_BASE_URLS")
        .unwrap_or_else(|_| format!(r#"{{"registry":"{registry_url}"}}"#));
    parse_service_base_urls(&raw)
}

pub(super) fn parse_service_base_urls(
    raw: &str,
) -> Result<BTreeMap<String, String>, GatewayConfigurationError> {
    let services: BTreeMap<String, String> = serde_json::from_str(raw).map_err(|error| {
        GatewayConfigurationError::Invalid("MCP_OPENAPI_BASE_URLS", error.to_string())
    })?;
    if services.is_empty() || services.iter().any(|(id, url)| invalid(id, url)) {
        return Err(GatewayConfigurationError::Invalid(
            "MCP_OPENAPI_BASE_URLS",
            "must map valid service IDs to non-empty base URLs".into(),
        ));
    }
    Ok(services)
}

fn invalid(id: &str, url: &str) -> bool {
    id.is_empty()
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
        || url.trim().is_empty()
        || url.trim() != url
        || invalid_base_url(url)
}

fn invalid_base_url(url: &str) -> bool {
    let Ok(uri) = url.parse::<http::Uri>() else {
        return true;
    };
    !matches!(uri.scheme_str(), Some("http" | "https"))
        || uri.authority().is_none()
        || uri
            .path_and_query()
            .is_some_and(|path_and_query| path_and_query.query().is_some())
        || url.contains('#')
}
