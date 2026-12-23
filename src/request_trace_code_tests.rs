use axum::{
    Router,
    body::{Body, to_bytes},
    http::header::ACCEPT,
    middleware::from_fn,
};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::SdkTracerProvider;
use serde_json::json;
use tower::ServiceExt;
use tracing_subscriber::{fmt, layer::SubscriberExt, registry};

use super::*;
use crate::auth::{AuthenticatedMcpPrincipal, log_buffer_test_support::LogBuffer};
use crate::{
    gateway_request_trace::trace_gateway_requests, main_tests::test_state, mcp::mcp_routes,
};

pub(crate) const READ: &[&str] = &["fideslayer:read"];

pub(crate) fn mcp_app() -> Router {
    mcp_routes::<()>(test_state(), vec!["localhost".into()], vec![])
}

/// A POST to /mcp as a principal with `scopes`, as auth attaches it.
pub(crate) fn post(body: &str, scopes: &[&str]) -> Request<Body> {
    let mut request = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, "application/json, text/event-stream")
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let principal = AuthenticatedMcpPrincipal {
        subject: "trace-test-user".into(),
        workspace_id: None,
        workspace_ids: vec!["workspace_1".into()],
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        effective_capabilities: vec![],
    };
    request.extensions_mut().insert(principal);
    request
}

/// Sends a request through the trace stack of main.rs and checks its trace code.
/// `in_body`: the reply text carries the code. A 4xx reply always logs it.
pub(crate) async fn check(name: &str, app: Router, request: Request<Body>, in_body: bool) {
    let logs = LogBuffer::default();
    let provider = SdkTracerProvider::builder().build();
    let fmt = fmt::layer().with_ansi(false).with_writer(logs.clone());
    let otel = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
    // A second dispatcher keeps tracing-core out of its single-dispatcher mode.
    let _second = tracing::Dispatch::new(registry());
    let _guard = tracing::subscriber::set_default(registry().with(otel).with(fmt));
    let app = app.layer(from_fn(add_trace_code_header));
    let response = trace_gateway_requests(app).oneshot(request).await.unwrap();
    let client_error = response.status().is_client_error();
    let headers = response.headers().clone();
    let header = headers["x-trace-id"].to_str().unwrap();
    let hex = header.len() == 32 && header.chars().all(|c| c.is_ascii_hexdigit());
    assert!(hex, "{name}: {header}");
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    if in_body {
        let code = format!("trace code {header}");
        assert!(text.contains(&code), "{name}: {text}");
        if text.contains("\"error\":") {
            let data = format!("\"trace_id\":\"{header}\"");
            assert!(text.contains(&data), "{name}: {text}");
        }
    }
    if in_body || client_error {
        let log = format!("trace_code={header}");
        assert!(logs.contents().contains(&log), "{name}: {log}");
    }
}

#[tokio::test]
async fn error_replies_carry_the_trace_code_and_log_it() {
    check("parse error", mcp_app(), post("{not json", READ), true).await;
    check("invalid request", mcp_app(), post("{\"id\":7}", READ), true).await;
    check("413", mcp_app(), post(&"a".repeat(5 << 20), READ), true).await;
    let m = json!({ "jsonrpc": "2.0", "id": 1, "method": "no/such_method" });
    check("no method", mcp_app(), post(&m.to_string(), READ), false).await;
    // A wrong Accept header makes rmcp answer 406: a 4xx, so the log holds the code.
    let mut wrong = post("{}", READ);
    let text_html = "text/html".parse().unwrap();
    wrong.headers_mut().insert(ACCEPT, text_html);
    check("406", mcp_app(), wrong, false).await;
}

#[tokio::test]
async fn replies_without_a_subscriber_keep_their_text_and_have_no_header_or_data() {
    let app = mcp_app().layer(from_fn(add_trace_code_header));
    let response = app.oneshot(post("{not json", READ)).await.unwrap();
    assert!(response.headers().get("x-trace-id").is_none());
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let rpc: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(rpc["error"]["message"], "Parse error");
    assert!(rpc["error"].get("data").is_none());
}
