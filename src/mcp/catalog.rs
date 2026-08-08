mod openapi;
mod schema;

#[cfg(test)]
mod tests;

use std::{collections::BTreeMap, sync::Arc};

use rmcp::model::{JsonObject, Tool};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct CatalogTool {
    pub name: String,
    pub read_only: bool,
    tool: Tool,
}

impl CatalogTool {
    pub fn tool(&self) -> Tool {
        self.tool.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct ToolCatalog {
    tools: BTreeMap<String, CatalogTool>,
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("OpenAPI document has no paths object")]
    MissingPaths,
    #[error("x-fideslayer-mcp.name must be a non-empty string")]
    MissingName,
    #[error("duplicate MCP tool name: {0}")]
    DuplicateName(String),
    #[error("invalid OpenAPI schema: {0}")]
    InvalidSchema(&'static str),
    #[error("Product API OpenAPI request failed: {0}")]
    Fetch(#[from] reqwest::Error),
}

impl ToolCatalog {
    pub async fn load(
        client: &reqwest::Client,
        product_api_url: &str,
    ) -> Result<Self, CatalogError> {
        let response = client
            .get(format!("{product_api_url}/api-docs/openapi.json"))
            .send()
            .await?
            .error_for_status()?;
        Self::from_openapi(response.json().await?)
    }

    pub fn from_openapi(document: serde_json::Value) -> Result<Self, CatalogError> {
        openapi::parse(document)
    }

    pub fn get(&self, name: &str, allow_mutations: bool) -> Option<&CatalogTool> {
        self.tools
            .get(name)
            .filter(|tool| allow_mutations || tool.read_only)
    }

    pub fn list(&self, allow_mutations: bool) -> Vec<Tool> {
        self.tools
            .values()
            .filter(|tool| allow_mutations || tool.read_only)
            .map(CatalogTool::tool)
            .collect()
    }
}

fn tool(name: &str, description: &str, read_only: bool, input_schema: JsonObject) -> CatalogTool {
    let tool = Tool::new(
        name.to_owned(),
        description.to_owned(),
        Arc::new(input_schema),
    )
    .with_annotations(rmcp::model::ToolAnnotations::new().read_only(read_only));
    CatalogTool {
        name: name.to_owned(),
        read_only,
        tool,
    }
}

fn catalog(tools: BTreeMap<String, CatalogTool>) -> ToolCatalog {
    ToolCatalog { tools }
}
