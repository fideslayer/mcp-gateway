use std::sync::Arc;

use axum::{Json, response::IntoResponse};
use http::request::Parts;
use reqwest::Client;
use rmcp::{
    ErrorData as McpError, RoleServer,
    handler::server::{common::Extension, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use tracing::warn;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub client: Client,
}

#[derive(Clone)]
pub struct McpGateway {
    state: Arc<AppState>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct FlowInput {
    /// FidesLayer flow identifier.
    flow_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct RunInput {
    /// FidesLayer run identifier.
    run_id: String,
}

fn success(value: Value) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(value.to_string())])
}

fn failure(message: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message.into())])
}

#[tool_router]
impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    #[tool(description = "List configured FidesLayer QA flows.")]
    async fn list_flows(
        &self,
        _context: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("list_flows", json!({}), &parts).await
    }

    #[tool(description = "Read one configured FidesLayer QA flow by flow_id.")]
    async fn get_flow(
        &self,
        Parameters(input): Parameters<FlowInput>,
        _context: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_flow", json!({ "flow_id": input.flow_id }), &parts)
            .await
    }

    #[tool(description = "Read one FidesLayer run status by run_id.")]
    async fn get_run_status(
        &self,
        Parameters(input): Parameters<RunInput>,
        _context: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_run_status", json!({ "run_id": input.run_id }), &parts)
            .await
    }

    #[tool(description = "Read one FidesLayer run Report by run_id.")]
    async fn get_run_report(
        &self,
        Parameters(input): Parameters<RunInput>,
        _context: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_run_report", json!({ "run_id": input.run_id }), &parts)
            .await
    }

    #[tool(description = "List one FidesLayer run Evidence Bundle artifacts by run_id.")]
    async fn list_run_evidence(
        &self,
        Parameters(input): Parameters<RunInput>,
        _context: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy(
            "list_run_evidence",
            json!({ "run_id": input.run_id }),
            &parts,
        )
        .await
    }

    async fn proxy(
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

        if !self.state.config.allow_mutations
            && !matches!(
                name,
                "list_flows"
                    | "get_flow"
                    | "get_run_status"
                    | "get_run_report"
                    | "list_run_evidence"
            )
        {
            return Ok(failure("Tool not available"));
        }

        let mut request = self
            .state
            .client
            .post(format!("{}/mcp", self.state.config.product_api_url))
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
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

#[tool_handler(router = Self::tool_router())]
impl rmcp::ServerHandler for McpGateway {}

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "fideslayer-mcp-gateway" }))
}

#[cfg(test)]
mod tests {
    use super::McpGateway;

    #[test]
    fn gateway_has_a_tool_router() {
        let router = McpGateway::tool_router();
        assert!(!router.list_all().is_empty());
    }
}
