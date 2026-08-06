use std::sync::Arc;

use http::request::Parts;
use reqwest::Client;
use rmcp::{ErrorData as McpError, model::CallToolResult};
use serde_json::{Value, json};
use tracing::warn;

use crate::config::Config;

use super::{
    McpGateway,
    responses::{failure, success},
};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub client: Client,
}

impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    pub(crate) async fn proxy(
        &self,
        name: &str,
        arguments: Value,
        parts: &Parts,
    ) -> Result<CallToolResult, McpError> {
        let auth = parts
            .headers
            .get("authorization")
            .and_then(|value| value.to_str().ok());
        if self.state.config.require_auth && !auth.is_some_and(|value| value.starts_with("Bearer "))
        {
            return Ok(failure("Authentication required"));
        }
        if !self.state.config.allow_mutations && !is_read_only(name) {
            return Ok(failure("Tool not available"));
        }
        let mut request = self
            .state
            .client
            .post(format!("{}/mcp", self.state.config.product_api_url))
            .json(&json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": name, "arguments": arguments }
            }));
        if let Some(value) = auth {
            request = request.header("authorization", value);
        }
        let response = request.send().await.map_err(|error| {
            warn!(%error, "product MCP request failed");
            McpError::internal_error("Product service unavailable", None)
        })?;
        if !response.status().is_success() {
            warn!(status = %response.status(), "product MCP returned an error");
            return Ok(failure("Product service unavailable"));
        }
        let body = response.json::<Value>().await.map_err(|error| {
            warn!(%error, "product MCP returned invalid JSON");
            McpError::internal_error("Product service returned invalid data", None)
        })?;
        Ok(success(body))
    }
}

fn is_read_only(name: &str) -> bool {
    matches!(
        name,
        "list_flows" | "get_flow" | "get_run_status" | "get_run_report" | "list_run_evidence"
    )
}
