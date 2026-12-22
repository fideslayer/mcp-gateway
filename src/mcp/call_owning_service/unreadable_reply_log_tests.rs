use http::StatusCode;

use super::reply_call_fixture::call_with;
use crate::auth::log_buffer_test_support::LogBuffer;

#[tokio::test]
async fn unreadable_2xx_reply_logs_tool_and_trace_code_without_body_text() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let error = call_with(
        "test__export",
        true,
        true,
        StatusCode::OK,
        "secret-reply-body",
    )
    .await
    .expect_err("an unreadable 2xx reply must fail");

    let trace_code = error
        .message
        .split_once("Trace code: ")
        .expect("the message names a trace code")
        .1
        .trim_end_matches('.');
    assert_eq!(trace_code.len(), 32, "{trace_code}");
    let logs = logs.contents();
    assert!(logs.contains("owning service reply unreadable"), "{logs}");
    assert!(logs.contains("tool=test__export"), "{logs}");
    assert!(logs.contains(&format!("trace_code={trace_code}")), "{logs}");
    assert!(!logs.contains("secret-reply-body"), "{logs}");
    assert!(!logs.contains("127.0.0.1"), "{logs}");
}

#[tokio::test]
async fn unreadable_error_reply_logs_its_reason_once_without_body_text() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let result = call_with(
        "test__export",
        true,
        true,
        StatusCode::BAD_GATEWAY,
        "secret-reply-body",
    )
    .await
    .unwrap();

    assert_eq!(result.is_error, Some(true));
    let logs = logs.contents();
    assert_eq!(
        logs.matches("owning service reply unreadable").count(),
        1,
        "{logs}"
    );
    assert!(logs.contains("reason=not_json"), "{logs}");
    assert!(!logs.contains("secret-reply-body"), "{logs}");
    assert!(!logs.contains("127.0.0.1"), "{logs}");
}
