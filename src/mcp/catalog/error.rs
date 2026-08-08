use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("OpenAPI document has no paths object")]
    MissingPaths,
    #[error("x-mcp.name must be a non-empty string")]
    MissingName,
    #[error("duplicate MCP tool name: {0}")]
    DuplicateName(String),
    #[error("invalid OpenAPI schema: {0}")]
    InvalidSchema(&'static str),
    #[error("OpenAPI document request failed: {0}")]
    Fetch(#[from] reqwest::Error),
    #[error("OpenAPI document file failed: {0}")]
    File(#[from] std::io::Error),
    #[error("OpenAPI document JSON failed: {0}")]
    Json(#[from] serde_json::Error),
}
