use http::request::Request;
use opentelemetry::trace::{TraceContextExt, TracerProvider as _};
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::info_span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::create_service_identity_assertion::ServiceIdentityAssertionError;
use super::map_owning_service_failure_to_mcp_error::{
    owning_service_could_not_be_reached, signed_service_identity_headers_could_not_be_created,
};
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::gateway_request_trace::GatewayRequestSpan;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool;

#[test]
fn signing_failure_reply_and_log_share_the_trace_code() {
    let logs = LogBuffer::default();
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")))
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(logs.clone())
                .with_ansi(false),
        );
    tracing::subscriber::with_default(subscriber, || {
        let span = info_span!("request");
        let trace_id = span.context().span().span_context().trace_id().to_string();
        let mut parts = Request::new(()).into_parts().0;
        parts.extensions.insert(GatewayRequestSpan(span));

        let error = signed_service_identity_headers_could_not_be_created(
            &ServiceIdentityAssertionError::Clock,
            &parts,
        );

        assert!(
            error.message.contains(&format!("Trace code: {trace_id}.")),
            "{}",
            error.message
        );
        assert!(
            logs.contents().contains(&format!("trace_code={trace_id}")),
            "{}",
            logs.contents()
        );
    });
}

#[tokio::test]
async fn write_tool_send_error_warns_that_a_change_may_be_applied() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    // Accept the connection and close it with no reply: the send fails after the connect.
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        drop(stream);
    });
    let error = reqwest::Client::new()
        .post(format!("http://{addr}/items"))
        .send()
        .await
        .unwrap_err();
    assert!(!error.is_connect(), "{error:?}");

    let tool = mutating_available_mcp_tool(format!("http://{addr}"));
    let parts = Request::new(()).into_parts().0;
    let reply = owning_service_could_not_be_reached(&tool, &error, &parts);

    assert!(
        reply.message.contains(
            "Service unavailable. A change can be applied already: check before you try again."
        ),
        "{}",
        reply.message
    );
}
