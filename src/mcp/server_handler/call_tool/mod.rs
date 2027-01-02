use std::time::Instant;

use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{CallToolRequestParams, CallToolResponse},
    service::RequestContext,
};
use serde_json::Value;

use crate::gateway_request_trace::mark_request_span_failed;
use crate::mcp::{
    McpGateway,
    call_owning_service::tool_error::ToolError,
    custom_tools::{list_workspaces_service, list_workspaces_tool},
    list_available_mcp_tools::find_available_mcp_tool,
    select_available_mcp_tool::requested_available_mcp_tool,
};
use crate::product_analytics::{
    ToolCallEvent, ToolCallOutcome, emit_tool_call_event, reported_tool_name,
};

mod trace_error_reply;

pub(super) async fn call_tool(
    gateway: &McpGateway,
    request: CallToolRequestParams,
    mut context: RequestContext<RoleServer>,
) -> Result<CallToolResponse, McpError> {
    let started_at = chrono::Utc::now();
    let started = Instant::now();
    let known_tool = request.name == list_workspaces_tool::NAME
        || find_available_mcp_tool(&gateway.state.catalog, &request.name, true).is_some();
    let tool = reported_tool_name(&request.name, known_tool);
    let trace_code = trace_error_reply::trace_code_of(&mut context);
    let attribution = context.extensions.get::<Parts>().and_then(|parts| {
        let principal = gateway.authenticated_mcp_principal(parts).ok()?;
        let can_write = principal.can_write(&gateway.state.config.write_scope);
        Some((principal.subject.clone(), can_write))
    });
    let result = dispatch_tool_call(gateway, request, context)
        .await
        .or_else(ToolError::into_reply);
    let result = trace_error_reply::add_trace_code(result, &trace_code, &tool);
    if let Some((distinct_id, can_write)) = attribution {
        let outcome = tool_call_outcome(&result);
        emit_tool_call_event(
            &gateway.state.client,
            gateway.state.config.posthog.as_ref(),
            &ToolCallEvent {
                distinct_id,
                tool,
                outcome,
                duration_ms: started.elapsed().as_millis() as u64,
                can_write,
                started_at,
            },
        );
    }
    result
}

fn tool_call_outcome(result: &Result<CallToolResponse, McpError>) -> ToolCallOutcome {
    match result {
        Ok(CallToolResponse::Complete(response)) if response.is_error == Some(true) => {
            ToolCallOutcome::Error
        }
        Err(_) => ToolCallOutcome::Error,
        Ok(_) => ToolCallOutcome::Ok,
    }
}

async fn dispatch_tool_call(
    gateway: &McpGateway,
    request: CallToolRequestParams,
    context: RequestContext<RoleServer>,
) -> Result<CallToolResponse, ToolError> {
    let parts = context
        .extensions
        .get::<Parts>()
        .ok_or(ToolError::HttpRequestContextMissing)?;
    let principal = gateway
        .authenticated_mcp_principal(parts)
        .inspect_err(|_| mark_request_span_failed(&parts.extensions))?;
    if request.name == list_workspaces_tool::NAME {
        return Ok(list_workspaces_service::call(principal).into());
    }
    let can_write = principal.can_write(&gateway.state.config.write_scope);
    let tool =
        requested_available_mcp_tool(&gateway.state.catalog, &request.name, can_write)?.clone();
    gateway
        .call_owning_service(
            &tool,
            Value::Object(request.arguments.unwrap_or_default()),
            parts,
        )
        .await
        .map(Into::into)
}

#[cfg(test)]
#[path = "call_tool_tests.rs"]
mod tests;
