use rmcp::model::JsonObject;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct GeneratedMcpToolCatalog {
    pub tools: Vec<GeneratedMcpTool>,
}

#[derive(Deserialize)]
pub(super) struct GeneratedMcpTool {
    pub name: String,
    pub service_id: String,
    pub description: String,
    pub input_schema: JsonObject,
    pub method: String,
    pub path: String,
    pub read_only: bool,
    pub json_statuses: Vec<u16>,
}
