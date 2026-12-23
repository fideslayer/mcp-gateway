use std::sync::Arc;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_subscriber::{fmt, layer::SubscriberExt};

use super::*;
use crate::{
    auth::{McpBearerTokenValidator, authenticate_mcp_request, log_buffer_test_support::LogBuffer},
    gateway_request_trace::trace_gateway_requests,
};

/// The production stack: bearer auth in front of the MCP routes.
fn auth_app() -> Router {
    let state = test_state();
    let validator = McpBearerTokenValidator::from_config(&state.config, state.client.clone());
    let auth = axum::middleware::from_fn_with_state(Arc::new(validator), authenticate_mcp_request);
    let mcp = mcp_routes(state.clone(), vec!["localhost".into()], vec![]);
    crate::gateway_routes()
        .merge(mcp)
        .with_state(state)
        .layer(auth)
}

fn tool_call(name: &str, arguments: &Value) -> Request<Body> {
    let params = json!({ "name": name, "arguments": arguments });
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params });
    post_request(&body.to_string(), &[])
}

/// A read tool without the required scope: the reply is an error result, not a JSON-RPC error.
fn tool_call_without_required_scope() -> Request<Body> {
    let mut request = tool_call(
        "registry__get_run",
        &json!({ "workspace_id": "workspace_1" }),
    );
    let caller = AuthenticatedMcpPrincipal {
        scopes: vec![],
        workspace_ids: vec!["workspace_1".into()],
        ..principal()
    };
    request.extensions_mut().insert(caller);
    request
}

/// Runs a request through the trace wrapper; the reply and the log must share its trace code.
async fn check(name: &str, app: Router, request: Request<Body>) {
    let logs = LogBuffer::default();
    let provider = SdkTracerProvider::builder().build();
    let fmt = fmt::layer().with_ansi(false).with_writer(logs.clone());
    let traced = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
    // A second dispatcher keeps tracing-core out of its single-dispatcher mode.
    let _second = tracing::Dispatch::new(tracing_subscriber::registry());
    let _guard =
        tracing::subscriber::set_default(tracing_subscriber::registry().with(traced).with(fmt));
    let text = body_text(trace_gateway_requests(app).oneshot(request).await.unwrap()).await;
    let rest = text.split("trace code ").nth(1).unwrap_or_default();
    let code: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
    assert_eq!(code.len(), 32, "{name}: {text}");
    let captured = logs.contents();
    let log_field = format!("trace_code={code}");
    assert!(captured.contains(&log_field), "{name}: LOG {captured}");
    if text.contains("\"error\":") {
        let data_field = format!("\"trace_code\":\"{code}\"");
        assert!(text.contains(&data_field), "{name}: DATA {text}");
    }
}

#[tokio::test]
async fn error_replies_carry_the_trace_code_and_log_it() {
    check("parse error", mcp_app(), post_request("{not json", &[])).await;
    check(
        "invalid request",
        mcp_app(),
        post_request("{\"id\":7}", &[]),
    )
    .await;
    check("413", mcp_app(), post_request(&"a".repeat(5 << 20), &[])).await;
    check("401", auth_app(), post_request("{not json", &[])).await;
    check(
        "unknown tool",
        mcp_app(),
        tool_call("no__such_tool", &json!({})),
    )
    .await;
    check(
        "missing scope",
        mcp_app(),
        tool_call_without_required_scope(),
    )
    .await;
}

#[tokio::test]
async fn replies_without_a_trace_keep_their_text_and_have_no_data() {
    let rpc = rpc_message(send(post_request("{not json", &[])).await).await;
    assert_eq!(rpc["error"]["message"], "Parse error");
    assert!(rpc["error"].get("data").is_none());
}
