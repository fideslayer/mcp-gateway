use std::path::PathBuf;

use serde::Deserialize;

use super::ConfigError;

/// A trusted OpenAPI document and the service that implements it.
#[derive(Clone, Debug, Deserialize)]
pub struct OpenApiService {
    /// Stable namespace used in exposed MCP tool names.
    pub id: String,
    /// HTTP(S) URL for the OpenAPI JSON document.
    pub spec_url: Option<String>,
    /// Local OpenAPI JSON file, useful for independently versioned specs.
    pub spec_path: Option<PathBuf>,
    /// Trusted base URL that receives the generated REST requests.
    pub base_url: String,
}

pub(super) fn services(product_api_url: &str) -> Result<Vec<OpenApiService>, ConfigError> {
    let raw =
        std::env::var("MCP_OPENAPI_SERVICES").unwrap_or_else(|_| default_services(product_api_url));
    let services: Vec<OpenApiService> = serde_json::from_str(&raw)
        .map_err(|error| ConfigError::Invalid("MCP_OPENAPI_SERVICES", error.to_string()))?;
    if services.is_empty() {
        return Err(ConfigError::Invalid(
            "MCP_OPENAPI_SERVICES",
            "must configure at least one service".into(),
        ));
    }
    for service in &services {
        validate(service)?;
    }
    Ok(services)
}

fn default_services(product_api_url: &str) -> String {
    format!(
        r#"[{{"id":"product","spec_url":"{product_api_url}/api-docs/openapi.json","base_url":"{product_api_url}"}}]"#,
    )
}

fn validate(service: &OpenApiService) -> Result<(), ConfigError> {
    if service.id.is_empty()
        || !service
            .id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return Err(ConfigError::Invalid(
            "MCP_OPENAPI_SERVICES",
            "id must use [A-Za-z0-9_]".into(),
        ));
    }
    if service.base_url.is_empty() || (service.spec_url.is_none() == service.spec_path.is_none()) {
        return Err(ConfigError::Invalid(
            "MCP_OPENAPI_SERVICES",
            "each service needs base_url and exactly one of spec_url or spec_path".into(),
        ));
    }
    Ok(())
}
