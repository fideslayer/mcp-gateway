use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("generated catalog JSON failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("generated catalog requires a base URL for service: {0}")]
    MissingBaseUrl(String),
    #[error("generated catalog has invalid HTTP method: {0}")]
    InvalidMethod(String),
    #[error("duplicate MCP tool name: {0}")]
    DuplicateName(String),
}
