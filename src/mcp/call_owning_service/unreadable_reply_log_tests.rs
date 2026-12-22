use http::StatusCode;

use super::reply_call_fixture::{JSON_200, call_with};
use crate::auth::log_buffer_test_support::LogBuffer;

#[tokio::test]
async fn unreadable_2xx_reply_logs_tool_without_trace_code_or_body_text() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let error = call_with(
        "test__export",
        true,
        JSON_200,
        StatusCode::OK,
        "secret-reply-body",
    )
    .await
    .expect_err("an unreadable 2xx reply must fail");

    assert!(!error.message.contains("Trace code"), "{}", error.message);
    let logs = logs.contents();
    assert!(logs.contains("owning service reply unreadable"), "{logs}");
    assert!(logs.contains("tool=test__export"), "{logs}");
    assert!(!logs.contains("trace_code="), "{logs}");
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
        JSON_200,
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
