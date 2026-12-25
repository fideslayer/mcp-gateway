use http::request::Request;

use super::owning_service_rejected_request;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;
use crate::mcp::call_owning_service::tool_error::ToolError;

#[test]
fn our_faults_get_the_status_not_the_service_text() {
    let parts = Request::new(()).into_parts().0;
    let tool = read_only_available_mcp_tool("http://unused".into());
    let body = serde_json::json!({ "error": "internal detail" });
    let ours = owning_service_rejected_request(
        &tool,
        reqwest::StatusCode::INTERNAL_SERVER_ERROR,
        &body,
        &parts,
    );
    assert_eq!(
        ours.to_string(),
        "Service request failed (HTTP 500): the FidesLayer service did not complete the request"
    );
    let mut write = read_only_available_mcp_tool("http://unused".into());
    write.read_only = false;
    let timed_out = owning_service_rejected_request(
        &write,
        reqwest::StatusCode::GATEWAY_TIMEOUT,
        &body,
        &parts,
    );
    assert!(matches!(timed_out, ToolError::ChangeTimedOut));
    let read_timed_out =
        owning_service_rejected_request(&tool, reqwest::StatusCode::GATEWAY_TIMEOUT, &body, &parts);
    assert_eq!(
        read_timed_out.to_string(),
        "Service request failed (HTTP 504): the FidesLayer service did not complete the request"
    );
    let caller =
        owning_service_rejected_request(&tool, reqwest::StatusCode::BAD_REQUEST, &body, &parts);
    assert!(caller.to_string().contains("internal detail"));
}
