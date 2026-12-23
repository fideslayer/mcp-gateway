use http::request::Parts;
use rmcp::ErrorData as McpError;
use tracing::warn;

use crate::{
    mcp::available_mcp_tool_catalog::AvailableMcpTool, request_trace_code::request_trace_code,
};

/// Logs a refused path parameter and returns its error. The log holds the name, never the value.
pub(super) fn log_refused_path_parameter(
    tool: &AvailableMcpTool,
    error: McpError,
    parts: &Parts,
) -> McpError {
    let trace_code = request_trace_code(&parts.extensions);
    warn!(
        trace_code = %trace_code.as_deref().unwrap_or("-"),
        tool = %tool.name,
        reason = %error.message,
        "path parameter refused"
    );
    error
}
