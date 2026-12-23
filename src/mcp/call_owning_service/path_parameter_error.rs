use crate::{
    gateway_request_trace::GatewayRequestSpan, mcp::available_mcp_tool_catalog::AvailableMcpTool,
};
use http::request::Parts;
use opentelemetry::trace::{TraceContextExt, TraceId};
use rmcp::ErrorData as McpError;
use thiserror::Error;
use tracing::warn;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// A path parameter that cannot be placed in the owning service URL.
#[derive(Debug, Error)]
pub(super) enum PathParameterError {
    #[error("Required path parameter missing: {0}. Add it to `path` and call again.")]
    Missing(String),
    #[error(
        "Invalid path parameter: {0}. The value is empty. Send a non-empty value and call again."
    )]
    Empty(String),
    #[error("Invalid path parameter: {0}. It is `.` or `..`. Send another value and call again.")]
    DotSegment(String),
    #[error(
        "Invalid path parameter: {0}. The value has a tab or line break. Remove it and call again."
    )]
    LineBreakOrTab(String),
}

impl PathParameterError {
    fn parameter(&self) -> &str {
        match self {
            Self::Missing(name)
            | Self::Empty(name)
            | Self::DotSegment(name)
            | Self::LineBreakOrTab(name) => name,
        }
    }

    fn rule(&self) -> &'static str {
        match self {
            Self::Missing(_) => "missing",
            Self::Empty(_) => "empty",
            Self::DotSegment(_) => "dot_segment",
            Self::LineBreakOrTab(_) => "line_break_or_tab",
        }
    }

    /// Logs the rejection and returns the error that the caller receives.
    pub(super) fn to_mcp_error(&self, tool: &AvailableMcpTool, parts: &Parts) -> McpError {
        let trace_code = trace_code(parts);
        warn!(
            tool = %tool.name,
            parameter = %self.parameter(),
            rule = %self.rule(),
            trace_code = %trace_code.as_deref().unwrap_or("-"),
            "path parameter rejected"
        );
        let message = match trace_code {
            Some(id) => format!("{self} (trace code: {id})"),
            None => self.to_string(),
        };
        McpError::invalid_params(message, None)
    }
}

/// The trace id of the request span, when the span has a valid one.
pub(super) fn trace_code(parts: &Parts) -> Option<String> {
    parts
        .extensions
        .get::<GatewayRequestSpan>()
        .map(|span| span.0.context().span().span_context().trace_id())
        .filter(|id| *id != TraceId::INVALID)
        .map(|id| id.to_string())
}
