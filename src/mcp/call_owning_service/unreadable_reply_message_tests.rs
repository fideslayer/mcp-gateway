use http::{Request, StatusCode};

use super::{
    map_owning_service_failure_to_mcp_error::owning_service_reply_unreadable,
    unreadable_reply::UnreadableReply,
};
use crate::mcp::available_mcp_tool_catalog::{
    AvailableMcpTool, available_mcp_tool_catalog_test_support::read_only_available_mcp_tool,
};

fn tool(read_only: bool) -> AvailableMcpTool {
    let mut tool = read_only_available_mcp_tool("http://127.0.0.1:1".into());
    tool.read_only = read_only;
    tool
}

async fn cut_off_error() -> reqwest::Error {
    reqwest::Client::new()
        .get("not a url")
        .send()
        .await
        .expect_err("an invalid URL must fail")
}

#[tokio::test]
async fn read_only_reply_error_names_the_cause_and_says_try_again() {
    let parts = Request::new(()).into_parts().0;
    let cases = [
        (UnreadableReply::Empty, "the reply body is empty"),
        (UnreadableReply::NotJson, "the reply is not valid JSON"),
        (
            UnreadableReply::Transport(cut_off_error().await),
            "the reply was cut off",
        ),
    ];
    for (reply, cause) in cases {
        let error = owning_service_reply_unreadable(&tool(true), StatusCode::OK, &reply, &parts);
        assert!(error.message.contains(cause), "{}", error.message);
        assert!(error.message.contains("Try again."), "{}", error.message);
        assert!(
            !error.message.contains("can be applied"),
            "{}",
            error.message
        );
    }
}

#[tokio::test]
async fn write_reply_error_names_the_cause_and_says_a_change_can_be_applied() {
    let parts = Request::new(()).into_parts().0;
    let cases = [
        (UnreadableReply::Empty, "the reply body is empty"),
        (UnreadableReply::NotJson, "the reply is not valid JSON"),
        (
            UnreadableReply::Transport(cut_off_error().await),
            "the reply was cut off",
        ),
    ];
    for (reply, cause) in cases {
        let error = owning_service_reply_unreadable(&tool(false), StatusCode::OK, &reply, &parts);
        assert!(error.message.contains(cause), "{}", error.message);
        assert!(
            error
                .message
                .contains("A change can be applied already: check before you try again."),
            "{}",
            error.message
        );
    }
}
