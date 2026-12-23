use http::StatusCode;
use serde_json::json;

use super::rejected_request_message::rejected_request_message;

#[test]
fn server_error_without_trace_omits_trace_code() {
    assert_eq!(
        rejected_request_message(StatusCode::BAD_GATEWAY, &json!({}), None, true),
        "Service request failed (HTTP 502). The service failed, and the fault is on our side. Try again."
    );
}

#[test]
fn server_error_on_write_tool_warns_that_a_change_may_exist() {
    assert_eq!(
        rejected_request_message(StatusCode::BAD_GATEWAY, &json!({}), Some("abc123"), false),
        "Service request failed (HTTP 502). The service failed, and the fault is on our side. A change can be applied already: check before you try again. Trace code: abc123."
    );
}
