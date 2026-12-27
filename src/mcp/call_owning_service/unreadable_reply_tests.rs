use http::StatusCode;

use super::reply_call_fixture::{JSON_200, NO_JSON, call_with};

#[tokio::test]
async fn unreadable_success_reply_is_an_error_without_trace_code_when_no_span() {
    let error = call_with("test__export", true, JSON_200, StatusCode::OK, "<html>")
        .await
        .expect_err("an unreadable 2xx reply must fail");
    assert!(
        error.message.contains("the reply is not valid JSON"),
        "{}",
        error.message
    );
    assert!(!error.message.contains("Trace code"), "{}", error.message);
}

#[tokio::test]
async fn empty_success_reply_of_a_json_status_is_an_error() {
    let error = call_with("test__export", true, JSON_200, StatusCode::OK, "")
        .await
        .expect_err("an empty 2xx reply on a JSON status must fail");
    assert!(
        error.message.contains("the reply body is empty"),
        "{}",
        error.message
    );
}

#[tokio::test]
async fn empty_reply_of_a_status_without_json_stays_successful() {
    let result = call_with("test__export", true, JSON_200, StatusCode::NO_CONTENT, "")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(false));
    let result = call_with("test__export", true, NO_JSON, StatusCode::OK, "")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn unreadable_error_reply_stays_a_tool_error() {
    let result = call_with(
        "test__export",
        true,
        JSON_200,
        StatusCode::BAD_GATEWAY,
        "<html>",
    )
    .await
    .unwrap();
    assert_eq!(result.is_error, Some(true));
}

#[tokio::test]
async fn raw_artifact_replies_stay_null_successes() {
    for name in ["registry__artifact", "registry__signed_artifact"] {
        let result = call_with(name, true, NO_JSON, StatusCode::OK, "%PDF-1.7 raw bytes")
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(false), "{name}");
    }
}
