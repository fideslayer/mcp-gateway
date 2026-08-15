use serde_json::{Map, Value, json};

use axum::{
    Json, Router,
    routing::{get, post},
};

use super::{
    workspaces_service,
    workspaces_test_support::{parts_for, reader, result_text, state_for},
    workspaces_tools,
};

fn arguments(pairs: Value) -> Map<String, Value> {
    pairs.as_object().cloned().unwrap()
}

#[tokio::test]
async fn write_tools_are_refused_without_an_effective_write_capability() {
    let state = state_for(Router::new().route(
        "/v1/workspaces",
        post(|| async { Json(json!({ "id": "should-not-be-created" })) }),
    ))
    .await;

    let result = workspaces_service::call(
        &state,
        &parts_for(reader()),
        &reader(),
        workspaces_tools::CREATE_NAME,
        &arguments(json!({ "name": "Guidde" })),
    )
    .await;

    assert_eq!(result.is_error, Some(true));
    assert!(result_text(&result).contains("write capability"));
}

#[tokio::test]
async fn reads_require_a_workspace_identifier() {
    let state = state_for(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        get(|| async { Json(json!({})) }),
    ))
    .await;

    let result = workspaces_service::call(
        &state,
        &parts_for(reader()),
        &reader(),
        workspaces_tools::GET_NAME,
        &arguments(json!({})),
    )
    .await;

    assert_eq!(result.is_error, Some(true));
    assert!(result_text(&result).contains("workspace_id is required"));
}
