use http::StatusCode;

use super::reply_call_fixture::{call_with, call_with_cut_off_reply};

#[tokio::test]
async fn html_success_reply_of_a_non_json_operation_is_a_null_success() {
    let result = call_with("test__swagger_ui", true, false, StatusCode::OK, "<html>")
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn cut_off_success_reply_of_a_raw_tool_is_an_error() {
    let error = call_with_cut_off_reply("registry__artifact", true, false)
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
    let error = call_with_cut_off_reply("test__export", true, true)
        .await
        .expect_err("a cut-off 2xx reply must fail");
    assert!(
        error.message.contains("the reply was cut off"),
        "{}",
        error.message
    );
}
