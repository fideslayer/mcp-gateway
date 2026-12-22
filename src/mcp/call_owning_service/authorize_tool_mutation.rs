use http::request::Parts;
use rmcp::model::CallToolResult;
use tracing::{Instrument, Span};

use crate::{
    gateway_configuration::GatewayConfiguration,
    gateway_request_trace::{GatewayRequestSpan, mark_request_span_failed},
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
    // rmcp runs tool calls on spawned tasks: name the request span, or the trace is cut here.
    let request_span = parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map_or_else(Span::current, |span| span.0.clone());
    let allowed = authorize(
        client,
        &config.auth_service_url,
        &config.auth_service_api_key,
        bearer_token,
        &authorization_request(tool, workspace_id),
    )
    .instrument(request_span)
    .await;
    // Err covers an unreachable Auth Service and any non-success reply from it.
    if allowed.is_err() {
        mark_request_span_failed(&parts.extensions);
    }
    if matches!(allowed, Ok(true)) {
        Ok(())
    } else {
        Err(Box::new(create_failed_mcp_tool_call_result(
            "Mutation authorization denied",
        )))
    }
}
