use http::request::Request;

use super::owning_service_rejected_request;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::read_only_available_mcp_tool;
use crate::mcp::call_owning_service::tool_error::ToolError;

#[test]
fn our_faults_get_the_unreachable_reply_not_the_service_text() {
    let parts = Request::new(()).into_parts().0;
    let tool = read_only_available_mcp_tool("http://unused".into());
    let body = serde_json::json!({ "error": "internal detail" });
    let ours = owning_service_rejected_request(
        &tool,
        reqwest::StatusCode::INTERNAL_SERVER_ERROR,
        &body,
        &parts,
    );
    assert!(matches!(ours, ToolError::ServiceUnreachable));
    let caller =
        owning_service_rejected_request(&tool, reqwest::StatusCode::BAD_REQUEST, &body, &parts);
    assert!(caller.to_string().contains("internal detail"));
}
