use std::collections::BTreeMap;

use super::ConfigError;

pub(super) fn service_base_urls(
    product_api_url: &str,
) -> Result<BTreeMap<String, String>, ConfigError> {
    let raw = std::env::var("MCP_OPENAPI_BASE_URLS")
        .unwrap_or_else(|_| format!(r#"{{"product":"{product_api_url}"}}"#));
    let services: BTreeMap<String, String> = serde_json::from_str(&raw)
        .map_err(|error| ConfigError::Invalid("MCP_OPENAPI_BASE_URLS", error.to_string()))?;
    if services.is_empty() || services.iter().any(|(id, url)| invalid(id, url)) {
        return Err(ConfigError::Invalid(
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
}
