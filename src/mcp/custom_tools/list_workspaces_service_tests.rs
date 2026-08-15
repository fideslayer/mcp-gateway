use axum::{Json, Router, routing::get};
use serde_json::json;

use super::{
    list_workspaces_service,
    workspaces_test_support::{parts_for, reader, result_text, state_for},
};

#[tokio::test]
async fn list_reads_workspaces_from_auth_service_rather_than_token_claims() {
    let state = state_for(Router::new().route(
        "/v1/workspaces",
        get(|| async {
            Json(json!([
                { "id": "workspace-created-after-login", "name": "Guidde" }
            ]))
        }),
    ))
    .await;

    // The principal's token claims name a different, stale Workspace set.
    let result = list_workspaces_service::call(&state, &parts_for(reader())).await;

    assert_ne!(result.is_error, Some(true), "{}", result_text(&result));
    let text = result_text(&result);
    assert!(
        text.contains("workspace-created-after-login"),
        "expected the authority's Workspaces, got {text}"
    );
    assert!(
        !text.contains("workspace_456"),
        "stale token claims must not be served, got {text}"
    );
}

#[tokio::test]
async fn list_reports_an_unavailable_authority_instead_of_empty_results() {
    let state = state_for(Router::new().route(
        "/v1/workspaces",
        get(|| async { http::StatusCode::INTERNAL_SERVER_ERROR }),
    ))
    .await;

    let result = list_workspaces_service::call(&state, &parts_for(reader())).await;

    assert_eq!(result.is_error, Some(true));
    assert!(result_text(&result).contains("Workspace request failed"));
}
