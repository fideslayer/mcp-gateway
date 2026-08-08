use http::request::Parts;
use rmcp::{ErrorData as McpError, model::CallToolResult};
use serde_json::{Value, json};
use tracing::warn;

use super::{
    McpGateway,
    catalog::CatalogTool,
    context::DownstreamContext,
    responses::{failure, success},
};

impl McpGateway {
    pub(crate) async fn proxy(
        &self,
        tool: &CatalogTool,
        arguments: Value,
        parts: &Parts,
    ) -> Result<CallToolResult, McpError> {
        let local_principal;
        let principal = match parts.extensions.get::<crate::auth::Principal>() {
            Some(principal) => principal,
            None if !self.state.config.require_auth => {
                local_principal = crate::auth::Principal {
                    subject: "local-development".into(),
                    workspace_id: "local-development".into(),
                    scopes: vec![self.state.config.required_scope.clone()],
                };
                &local_principal
            }
            None => {
                return Err(McpError::internal_error(
                    "Authentication context missing",
                    None,
                ));
            }
        };
        if !principal
            .scopes
            .iter()
            .any(|scope| scope == &self.state.config.required_scope)
        {
            return Ok(failure("Required scope missing"));
        }
        if !self.state.config.allow_mutations && !tool.read_only {
            return Ok(failure("Tool not available"));
        }
        let context = DownstreamContext::new(
            &self.state.config.downstream_context_secret,
            &principal.subject,
            &principal.workspace_id,
        )
        .and_then(|context| context.headers())
        .map_err(|error| {
            warn!(%error, "downstream context generation failed");
            McpError::internal_error("Product service unavailable", None)
        })?;
        let request = self
            .state
            .client
            .post(format!("{}/mcp", self.state.config.product_api_url))
            .header("x-mcp-api-key", &self.state.config.downstream_api_key)
            .headers(context)
            .json(&json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool.name, "arguments": arguments }
            }));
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
