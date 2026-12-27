use serde_json::json;

use super::workspace_path_tests::{gateway, parts};
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::workspace_path_tool;

#[tokio::test]
async fn rejects_a_path_workspace_that_disagrees_with_the_selected_workspace() {
    let error = gateway()
        .call_owning_service(
            &workspace_path_tool("http://127.0.0.1:9".into()),
            json!({ "workspace_id": "workspace_456", "path": { "workspace_id": "other" } }),
            &parts(),
        )
        .await
        .unwrap_err()
        .into_mcp_error();

    assert_eq!(error.message, "workspace selection conflict");
}
