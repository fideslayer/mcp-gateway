use http::StatusCode;
use serde_json::json;

use super::map_owning_service_failure_to_mcp_error::rejected_request_message;

#[test]
fn server_error_without_trace_omits_trace_code() {
    assert_eq!(
        rejected_request_message(StatusCode::BAD_GATEWAY, &json!({}), None),
        "Service request failed (HTTP 502). Try again."
    );
}
