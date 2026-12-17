use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::{oauth_routes, oauth_test_state::oauth_test_state};

pub(super) async fn register(
    client_id: Option<&str>,
    body: &str,
) -> (StatusCode, serde_json::Value) {
    let response = oauth_routes()
        .with_state(oauth_test_state("https://mcp.example", client_id))
        .oneshot(
            Request::post("/register")
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
