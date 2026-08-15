use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::HeaderMap,
    routing::{patch, post},
};
use serde_json::{Map, Value, json};

use super::{
    workspaces_service,
    workspaces_test_support::{parts_for, result_text, state_for, writer},
    workspaces_tools,
};

type Captured = Arc<Mutex<Option<(HeaderMap, Value)>>>;

async fn capture(
    State(captured): State<Captured>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    *captured.lock().unwrap() = Some((headers, body));
    Json(json!({ "id": "workspace-new", "name": "Guidde" }))
}

fn arguments(pairs: Value) -> Map<String, Value> {
    pairs.as_object().cloned().unwrap()
}

#[tokio::test]
async fn create_forwards_the_caller_token_and_service_key_to_auth_service() {
    let captured: Captured = Arc::new(Mutex::new(None));
    let state = state_for(
        Router::new()
            .route("/v1/workspaces", post(capture))
            .with_state(Arc::clone(&captured)),
    )
    .await;

    let result = workspaces_service::call(
        &state,
        &parts_for(writer()),
        &writer(),
        workspaces_tools::CREATE_NAME,
        &arguments(json!({ "name": "Guidde" })),
    )
    .await;

    assert_ne!(result.is_error, Some(true), "{}", result_text(&result));
    let (headers, body) = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["authorization"], "Bearer caller-token");
    assert_eq!(headers["x-auth-service-key"], "auth-service-key");
    assert_eq!(body, json!({ "name": "Guidde" }));
}

#[tokio::test]
async fn update_sends_a_patch_with_the_encoded_workspace_identifier() {
    let seen = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&seen);
    let state = state_for(Router::new().route(
        "/v1/workspaces/{workspace_id}",
        patch(move |Path(id): Path<String>, Json(body): Json<Value>| {
            let recorded = Arc::clone(&recorded);
            async move {
                *recorded.lock().unwrap() = Some((id, body));
                Json(json!({ "id": "workspace/main", "name": "Renamed" }))
            }
        }),
    ))
    .await;

    let result = workspaces_service::call(
        &state,
        &parts_for(writer()),
        &writer(),
        workspaces_tools::UPDATE_NAME,
        &arguments(json!({ "workspace_id": "workspace/main", "name": "Renamed" })),
    )
    .await;

    assert_ne!(result.is_error, Some(true), "{}", result_text(&result));
    let (id, body) = seen.lock().unwrap().take().unwrap();
    assert_eq!(id, "workspace/main");
    assert_eq!(body, json!({ "name": "Renamed" }));
}
