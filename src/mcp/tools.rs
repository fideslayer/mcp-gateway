use std::sync::Arc;

use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    handler::server::{common::Extension, wrapper::Parameters},
    model::CallToolResult,
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use serde_json::json;

use super::{
    AppState,
    types::{FlowInput, RunInput},
};

#[derive(Clone)]
pub struct McpGateway {
    pub(crate) state: Arc<AppState>,
}

#[tool_router]
impl McpGateway {
    #[tool(description = "List configured FidesLayer QA flows.")]
    async fn list_flows(
        &self,
        _: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("list_flows", json!({}), &parts).await
    }

    #[tool(description = "Read one configured FidesLayer QA flow by flow_id.")]
    async fn get_flow(
        &self,
        Parameters(input): Parameters<FlowInput>,
        _: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_flow", json!({ "flow_id": input.flow_id }), &parts)
            .await
    }

    #[tool(description = "Read one FidesLayer run status by run_id.")]
    async fn get_run_status(
        &self,
        Parameters(input): Parameters<RunInput>,
        _: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_run_status", json!({ "run_id": input.run_id }), &parts)
            .await
    }

    #[tool(description = "Read one FidesLayer run Report by run_id.")]
    async fn get_run_report(
        &self,
        Parameters(input): Parameters<RunInput>,
        _: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy("get_run_report", json!({ "run_id": input.run_id }), &parts)
            .await
    }

    #[tool(description = "List one FidesLayer run Evidence Bundle artifacts by run_id.")]
    async fn list_run_evidence(
        &self,
        Parameters(input): Parameters<RunInput>,
        _: RequestContext<RoleServer>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        self.proxy(
            "list_run_evidence",
            json!({ "run_id": input.run_id }),
            &parts,
        )
        .await
    }
}

#[tool_handler(router = Self::tool_router())]
impl rmcp::ServerHandler for McpGateway {}

#[cfg(test)]
mod tests {
    use super::McpGateway;

    #[test]
    fn gateway_has_a_tool_router() {
        assert!(!McpGateway::tool_router().list_all().is_empty());
    }
}
