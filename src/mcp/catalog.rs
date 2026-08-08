use std::collections::BTreeMap;

use reqwest::Method;
use rmcp::model::Tool;

pub use error::CatalogError;

mod error;
mod generated;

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
    pub fn from_generated(base_urls: &BTreeMap<String, String>) -> Result<Self, CatalogError> {
        let generated: generated::Catalog =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/tool_catalog.json")))?;
        let mut catalog = Self::default();
        for generated in generated.tools {
            let base_url = base_urls
                .get(&generated.service_id)
                .ok_or_else(|| CatalogError::MissingBaseUrl(generated.service_id.clone()))?;
            let method = Method::from_bytes(generated.method.as_bytes())
                .map_err(|_| CatalogError::InvalidMethod(generated.method.clone()))?;
            let tool = Tool::new(
                generated.name.clone(),
                generated.description,
                std::sync::Arc::new(generated.input_schema),
            )
            .with_annotations(rmcp::model::ToolAnnotations::new().read_only(generated.read_only));
            let name = generated.name.clone();
            if catalog
                .0
                .insert(
                    name.clone(),
                    CatalogTool {
                        name,
                        method,
                        path: generated.path,
                        base_url: base_url.trim_end_matches('/').into(),
                        read_only: generated.read_only,
                        tool,
                    },
                )
                .is_some()
            {
                return Err(CatalogError::DuplicateName(generated.name));
            }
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
}

#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
