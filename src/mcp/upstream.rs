mod arguments;

use http::{HeaderMap, request::Parts};
use rmcp::{ErrorData as McpError, model::CallToolResult};
use serde_json::Value;
use tracing::warn;

use super::{
    McpGateway,
    catalog::CatalogTool,
    context::DownstreamContext,
    responses::{failure, success},
};
use arguments::{endpoint, query};

impl McpGateway {
    pub(crate) async fn proxy(
        &self,
        tool: &CatalogTool,
        arguments: Value,
        parts: &Parts,
    ) -> Result<CallToolResult, McpError> {
        let principal = self.principal(parts)?;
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
            McpError::internal_error("Service unavailable", None)
        })?;
        let arguments = arguments.as_object().cloned().unwrap_or_default();
        let mut trace_headers = HeaderMap::new();
        crate::telemetry::inject_current_context(&mut trace_headers);
        let request = self
            .state
            .client
            .request(tool.method.clone(), endpoint(tool, &arguments)?)
            .header("x-mcp-api-key", &self.state.config.downstream_api_key)
            .headers(context)
            .headers(trace_headers)
            .query(&query(&arguments));
        let response = match arguments.get("body") {
            Some(body) => request.json(body),
            None => request,
        }
        .send()
        .await
        .map_err(|error| {
            warn!(%error, tool = %tool.name, "OpenAPI request failed");
            McpError::internal_error("Service unavailable", None)
        })?;
        let status = response.status();
        let body = response.json::<Value>().await.unwrap_or(Value::Null);
        if !status.is_success() {
            warn!(%status, tool = %tool.name, "OpenAPI service returned an error");
            return Ok(failure("Service request failed"));
        }
        Ok(success(body))
    }

    fn principal<'a>(&'a self, parts: &'a Parts) -> Result<&'a crate::auth::Principal, McpError> {
        parts
            .extensions
            .get::<crate::auth::Principal>()
            .ok_or_else(|| McpError::internal_error("Authentication context missing", None))
    }
}
