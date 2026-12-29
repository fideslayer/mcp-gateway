use http::request::{Parts, Request};
use reqwest::StatusCode;
use serde_json::json;
use tracing::Level;

use super::{
    owning_service_could_not_be_reached, owning_service_rejected_request,
    signed_service_identity_headers_could_not_be_created,
};
use crate::auth::log_buffer_test_support::LogBuffer;
use crate::gateway_request_trace::GatewayRequestSpan;
use crate::mcp::{
    available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
    call_owning_service::create_service_identity_assertion::ServiceIdentityAssertionError,
};

/// Runs `call` with a log subscriber and returns the text it logged.
fn logs_of(call: impl FnOnce()) -> String {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, call);
    logs.contents()
}

fn parts() -> Parts {
    Request::new(()).into_parts().0
}

#[test]
fn signing_failure_logs_at_error() {
    let logs = logs_of(|| {
        signed_service_identity_headers_could_not_be_created(
            &ServiceIdentityAssertionError::Clock,
            &parts(),
        );
    });

    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(!logs.contains(" WARN "), "{logs}");
}

#[tokio::test]
async fn unreachable_owning_service_logs_at_error() {
    // Port 0 cannot be connected, so the send fails in the transport.
    let error = reqwest::Client::new()
        .get("http://127.0.0.1:0")
        .send()
        .await
        .unwrap_err();
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let logs = logs_of(|| {
        owning_service_could_not_be_reached(&tool, &error, &parts());
    });

    assert!(logs.contains(" ERROR "), "{logs}");
    assert!(!logs.contains(" WARN "), "{logs}");
}

#[test]
fn owning_service_rejection_logs_at_the_level_of_its_fault() {
    let tool = read_only_available_mcp_tool("http://127.0.0.1:0".into());
    let cases = [
        (StatusCode::BAD_REQUEST, Level::WARN),
        (StatusCode::FORBIDDEN, Level::WARN),
        (StatusCode::NOT_FOUND, Level::WARN),
        (StatusCode::CONFLICT, Level::WARN),
        (StatusCode::PAYLOAD_TOO_LARGE, Level::WARN),
        (StatusCode::UNPROCESSABLE_ENTITY, Level::WARN),
        (StatusCode::METHOD_NOT_ALLOWED, Level::WARN),
        (StatusCode::UNSUPPORTED_MEDIA_TYPE, Level::WARN),
        (StatusCode::FOUND, Level::ERROR),
        (StatusCode::UNAUTHORIZED, Level::ERROR),
        (StatusCode::TOO_MANY_REQUESTS, Level::ERROR),
        (StatusCode::INTERNAL_SERVER_ERROR, Level::ERROR),
        (StatusCode::BAD_GATEWAY, Level::ERROR),
    ];
    for (status, level) in cases {
        let logs = logs_of(|| {
            let span = tracing::info_span!("request", otel.status_code = tracing::field::Empty);
            let mut request = parts();
            request.extensions.insert(GatewayRequestSpan(span.clone()));
            let _entered = span.enter();
            owning_service_rejected_request(&tool, status, &json!({}), &request);
        });

        assert!(logs.contains(&format!(" {level} ")), "{status}: {logs}");
        assert!(logs.contains("status="), "{status}: {logs}");
        assert!(logs.contains("trace_code="), "{status}: {logs}");
        assert_eq!(
            logs.contains("otel.status_code"),
            level == Level::ERROR,
            "{status}: {logs}"
        );
    }
}
