use axum::{Router, routing::post};
use serde_json::{Map, Value, json};

use super::{
    workspaces_service,
    workspaces_test_support::{parts_for, result_text, state_for, writer},
    workspaces_tools,
};

fn arguments(pairs: Value) -> Map<String, Value> {
    pairs.as_object().cloned().unwrap()
}

#[tokio::test]
async fn archive_surfaces_the_last_active_workspace_conflict() {
    let state = state_for(Router::new().route(
        "/v1/workspaces/{workspace_id}/archive",
        post(|| async {
            (
                http::StatusCode::CONFLICT,
                "the caller would have no active workspace remaining",
            )
        }),
    ))
    .await;

    let result = workspaces_service::call(
        &state,
        &parts_for(writer()),
        &writer(),
        workspaces_tools::ARCHIVE_NAME,
        &arguments(json!({ "workspace_id": "only-workspace" })),
    )
    .await;

    assert_eq!(result.is_error, Some(true));
    assert!(
        result_text(&result).contains("no active workspace remaining"),
        "{}",
        result_text(&result)
    );
}
