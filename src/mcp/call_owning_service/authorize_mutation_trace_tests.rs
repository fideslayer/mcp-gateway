use crate::{
    gateway_observability::trace_tests::{assert_callers_trace, run},
    mcp::{
        authorize_mutation::{authorization_request, authorize},
        available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool,
    },
};

#[tokio::test]
async fn the_authorize_call_carries_the_trace_of_the_current_span() {
    let tool = mutating_available_mcp_tool("http://registry.test".into());
    let request = authorization_request(&tool, "workspace_456");
    let bearer = http::HeaderValue::from_static("Bearer caller-token");
    let call = |url: String| async move {
        let span = tracing::Span::current();
        authorize(
            &reqwest::Client::new(),
            &url,
            "key",
            &bearer,
            &request,
            &span,
        )
        .await
    };
    let (result, (traceparent, has_tracestate)) = run(call).await;
    assert_eq!(result, Ok(true));
    assert_callers_trace(&traceparent, has_tracestate);
}
