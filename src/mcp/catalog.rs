mod error;
mod openapi;
mod parameters;
mod schema;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use reqwest::Method;
use rmcp::model::{JsonObject, Tool};

use crate::config::OpenApiService;

pub use error::CatalogError;

#[derive(Clone, Debug)]
pub struct CatalogTool {
    pub name: String,
    pub method: Method,
    pub path: String,
    pub base_url: String,
    pub read_only: bool,
    tool: Tool,
}

impl CatalogTool {
    pub fn tool(&self) -> Tool {
        self.tool.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct ToolCatalog(BTreeMap<String, CatalogTool>);

impl ToolCatalog {
    pub async fn load(
        client: &reqwest::Client,
        services: &[OpenApiService],
    ) -> Result<Self, CatalogError> {
        let mut catalog = Self::default();
        for service in services {
            catalog.add(openapi::load(client, service).await?)?;
        }
        Ok(catalog)
    }

    pub fn get(&self, name: &str, allow_mutations: bool) -> Option<&CatalogTool> {
        self.0
            .get(name)
            .filter(|tool| allow_mutations || tool.read_only)
    }

    pub fn list(&self, allow_mutations: bool) -> Vec<Tool> {
        self.0
            .values()
            .filter(|tool| allow_mutations || tool.read_only)
            .map(CatalogTool::tool)
            .collect()
    }

    fn add(&mut self, tools: Vec<CatalogTool>) -> Result<(), CatalogError> {
        for tool in tools {
            let name = tool.name.clone();
            if self.0.insert(name.clone(), tool).is_some() {
                return Err(CatalogError::DuplicateName(name));
            }
        }
        Ok(())
    }
}

fn tool(
    name: String,
    description: String,
    input_schema: JsonObject,
    service: &OpenApiService,
    method: Method,
    path: String,
    read_only: bool,
) -> CatalogTool {
    let tool = Tool::new(name.clone(), description, std::sync::Arc::new(input_schema))
        .with_annotations(rmcp::model::ToolAnnotations::new().read_only(read_only));
    CatalogTool {
        name,
        method,
        path,
        base_url: service.base_url.trim_end_matches('/').into(),
        read_only,
        tool,
    }
}
