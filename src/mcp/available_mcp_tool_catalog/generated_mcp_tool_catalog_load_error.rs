use thiserror::Error;

#[derive(Debug, Error)]
pub enum GeneratedMcpToolCatalogLoadError {
    #[error("generated MCP tool catalog JSON failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("generated MCP tool catalog requires a base URL for service: {0}")]
    MissingServiceBaseUrl(String),
    #[error("generated MCP tool catalog has invalid HTTP method: {0}")]
    InvalidHttpMethod(String),
    #[error("generated MCP tool catalog contains duplicate tool name: {0}")]
    DuplicateMcpToolName(String),
}
