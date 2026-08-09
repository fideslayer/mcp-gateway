use rmcp::model::JsonObject;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Catalog {
    pub tools: Vec<Tool>,
}

#[derive(Deserialize)]
pub(super) struct Tool {
    pub name: String,
    pub service_id: String,
    pub description: String,
    pub input_schema: JsonObject,
    pub method: String,
    pub path: String,
    pub read_only: bool,
}
