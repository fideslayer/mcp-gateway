use http::StatusCode;

use super::reply_call_fixture::{JSON_200, NO_JSON, call_with, call_with_cut_off_reply};
use crate::auth::log_buffer_test_support::LogBuffer;

#[tokio::test]
async fn html_success_reply_of_a_non_json_operation_is_a_null_success() {
    let result = call_with("test__swagger_ui", true, NO_JSON, StatusCode::OK, "<html>")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn non_json_reply_is_a_success_on_a_2xx_status_that_declares_no_json() {
    let result = call_with(
        "test__export",
        true,
        JSON_200,
        StatusCode::ACCEPTED,
        "<html>",
    )
    .await
    .unwrap();
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn non_json_success_reply_without_json_logs_once_without_body_text() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let result = call_with(
        "registry__artifact",
        true,
        NO_JSON,
        StatusCode::OK,
        "secret-reply-body",
    )
    .await
    .unwrap();

    assert_eq!(result.is_error, Some(false));
    let logs = logs.contents();
    assert_eq!(
        logs.matches("owning service reply is not JSON").count(),
        1,
        "{logs}"
    );
    assert!(logs.contains("tool=registry__artifact"), "{logs}");
    assert!(logs.contains("status=200"), "{logs}");
    assert!(!logs.contains("secret-reply-body"), "{logs}");
}

#[tokio::test]
async fn cut_off_success_reply_of_a_raw_tool_is_an_error() {
    let error = call_with_cut_off_reply("registry__artifact", true, NO_JSON)
        .await
        .expect_err("a cut-off 2xx reply must fail");
    assert!(
        error.message.contains("the reply was cut off"),
        "{}",
        error.message
    );
    assert!(error.message.contains("Try again."), "{}", error.message);
}

#[tokio::test]
async fn cut_off_success_reply_of_a_json_operation_is_an_error() {
    let error = call_with_cut_off_reply("test__export", true, JSON_200)
        .await
        .expect_err("a cut-off 2xx reply must fail");
    assert!(
        error.message.contains("the reply was cut off"),
        "{}",
        error.message
    );
}
