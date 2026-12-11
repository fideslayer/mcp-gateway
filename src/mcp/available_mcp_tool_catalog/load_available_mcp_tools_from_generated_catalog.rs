use std::collections::BTreeMap;

use reqwest::Method;
use rmcp::model::Tool;

use super::{
    GeneratedMcpToolCatalogLoadError, add_workspace_selection::with_workspace_selection,
    generated_mcp_tool_catalog_schema::GeneratedMcpToolCatalog,
};

/// Only the Registry's workspace list runs unscoped; it alone gets the caller bearer.
pub(super) fn requires_workspace_selection(service_id: &str, method: &Method, path: &str) -> bool {
    !(service_id == "registry" && *method == Method::GET && path == "/api/v1/workspaces")
}

#[derive(Clone, Debug)]
pub struct AvailableMcpTool {
    pub name: String,
    pub method: Method,
    pub path: String,
    pub base_url: String,
    pub read_only: bool,
    pub requires_workspace_selection: bool,
    pub(super) tool: Tool,
}

impl AvailableMcpTool {
    pub fn tool(&self) -> Tool {
        self.tool.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct AvailableMcpToolCatalog(BTreeMap<String, AvailableMcpTool>);

impl AvailableMcpToolCatalog {
    pub fn load_from_generated_catalog(
        base_urls: &BTreeMap<String, String>,
    ) -> Result<Self, GeneratedMcpToolCatalogLoadError> {
        let generated: GeneratedMcpToolCatalog =
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/tool_catalog.json")))?;
        let mut catalog = Self::default();
        for generated_tool in generated.tools {
            let base_url = base_urls.get(&generated_tool.service_id).ok_or_else(|| {
                GeneratedMcpToolCatalogLoadError::MissingServiceBaseUrl(
                    generated_tool.service_id.clone(),
                )
            })?;
            let method = Method::from_bytes(generated_tool.method.as_bytes()).map_err(|_| {
                GeneratedMcpToolCatalogLoadError::InvalidHttpMethod(generated_tool.method.clone())
            })?;
            let requires_workspace_selection = requires_workspace_selection(
                &generated_tool.service_id,
                &method,
                &generated_tool.path,
            );
            let tool = Tool::new(
                generated_tool.name.clone(),
                generated_tool.description,
                std::sync::Arc::new(with_workspace_selection(
                    generated_tool.input_schema,
                    requires_workspace_selection,
                )),
            )
            .with_annotations(
                rmcp::model::ToolAnnotations::new().read_only(generated_tool.read_only),
            );
            let name = generated_tool.name.clone();
            if catalog
                .0
                .insert(
                    name.clone(),
                    AvailableMcpTool {
                        name,
                        method,
                        path: generated_tool.path,
                        base_url: base_url.trim_end_matches('/').into(),
                        read_only: generated_tool.read_only,
                        requires_workspace_selection,
                        tool,
                    },
                )
                .is_some()
            {
                return Err(GeneratedMcpToolCatalogLoadError::DuplicateMcpToolName(
                    generated_tool.name,
                ));
            }
        }
        Ok(catalog)
    }

    pub fn find_available_tool(&self, can_write: bool, name: &str) -> Option<&AvailableMcpTool> {
        self.0.get(name).filter(|tool| tool.read_only || can_write)
    }

    pub fn list_available_tools(&self, can_write: bool) -> Vec<Tool> {
        self.0
            .values()
            .filter(|tool| tool.read_only || can_write)
            .map(AvailableMcpTool::tool)
            .collect()
    }
}
