use http::request::Parts;
use rmcp::model::CallToolResult;
use tracing::Span;

use crate::{
    auth_service_outage::log_auth_service_outage,
    gateway_configuration::GatewayConfiguration,
    gateway_request_trace::{GatewayRequestSpan, mark_request_span_failed_as},
    mcp::{
        authorize_mutation::{authorization_request, authorize},
        available_mcp_tool_catalog::AvailableMcpTool,
        create_mcp_tool_call_result::create_failed_mcp_tool_call_result,
    },
};

/// Requires an Auth Service decision before forwarding a mutating MCP tool.
pub(super) async fn authorize_tool_mutation(
    tool: &AvailableMcpTool,
    workspace_id: Option<&str>,
    parts: &Parts,
    client: &reqwest::Client,
    config: &GatewayConfiguration,
) -> Result<(), Box<CallToolResult>> {
    if tool.read_only {
        return Ok(());
    }
    let Some(workspace_id) = workspace_id else {
        return Err(Box::new(create_failed_mcp_tool_call_result(
            "Workspace selection required",
        )));
    };
    let Some(bearer_token) = parts.headers.get(http::header::AUTHORIZATION) else {
        return Err(Box::new(create_failed_mcp_tool_call_result(
            "Authentication context missing",
        )));
    };
    let allowed = authorize(
        client,
        &config.auth_service_url,
        &config.auth_service_api_key,
        bearer_token,
        &authorization_request(tool, workspace_id),
    )
    .await;
    match allowed {
        Ok(true) => Ok(()),
        Ok(false) => Err(Box::new(create_failed_mcp_tool_call_result(
            "Mutation authorization denied",
        ))),
        Err(outage) => {
            // rmcp runs handlers on spawned tasks, so the current span is not the request span.
            let span = parts.extensions.get::<GatewayRequestSpan>();
            let span = span.map_or_else(Span::current, |request| request.0.clone());
            log_auth_service_outage("authorize", outage, &span);
            mark_request_span_failed_as(&parts.extensions, "Auth Service request failed");
            Err(Box::new(create_failed_mcp_tool_call_result(
                "Authorization service unavailable. Try again.",
            )))
        }
    }
}
