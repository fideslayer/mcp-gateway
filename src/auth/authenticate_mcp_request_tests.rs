use std::{future::IntoFuture, sync::Arc};

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{get, post},
};

use super::{McpBearerTokenValidator, authenticate_mcp_request};

/// Sends one request through the MCP bearer guard while Auth Service answers `auth_status`.
/// Returns the gateway status, and whether it set Retry-After and WWW-Authenticate.
async fn sign_in_through_guard(auth_status: StatusCode) -> (StatusCode, bool, bool) {
    let auth_app = Router::new().route("/v1/verify", post(move || async move { auth_status }));
    let auth_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth_address = auth_listener.local_addr().unwrap();
    let auth_server = tokio::spawn(axum::serve(auth_listener, auth_app).into_future());
    let validator = McpBearerTokenValidator {
        auth_service_url: format!("http://{auth_address}"),
        auth_service_api_key: "test-service-key".into(),
        required_scope: "fideslayer:read".into(),
        metadata_url: "https://mcp.example/.well-known".into(),
        client: crate::trusted_http_client::build().unwrap(),
    };
    let gateway =
        Router::new()
            .route("/mcp", get(|| async { "ok" }))
            .layer(middleware::from_fn_with_state(
                Arc::new(validator),
                authenticate_mcp_request,
            ));
    let gateway_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let gateway_address = gateway_listener.local_addr().unwrap();
    let gateway_server = tokio::spawn(axum::serve(gateway_listener, gateway).into_future());

    let response = reqwest::Client::new()
        .get(format!("http://{gateway_address}/mcp"))
        .header("authorization", "Bearer test-token")
        .send()
        .await
        .unwrap();
    let status = response.status();
    let retry_after = response.headers().contains_key("retry-after");
    let challenge = response.headers().contains_key("www-authenticate");
    gateway_server.abort();
    auth_server.abort();
    (status, retry_after, challenge)
}

#[tokio::test]
async fn an_outage_answers_503_with_retry_after_and_no_challenge() {
    let (status, retry_after, challenge) = sign_in_through_guard(StatusCode::BAD_GATEWAY).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(retry_after, "Retry-After missing");
    assert!(!challenge, "WWW-Authenticate must not be sent on an outage");
}

#[tokio::test]
async fn a_refused_token_stays_401_with_a_challenge() {
    let (status, retry_after, challenge) = sign_in_through_guard(StatusCode::UNAUTHORIZED).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(challenge, "WWW-Authenticate missing on a refusal");
    assert!(!retry_after, "Retry-After must not be sent on a refusal");
}
