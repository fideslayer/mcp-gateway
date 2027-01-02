use std::{future::IntoFuture, sync::Arc};

use axum::{
    Router,
    http::StatusCode,
    middleware,
    routing::{get, post},
};

use super::{McpBearerTokenValidator, authenticate_mcp_request};

/// Sends one request through the MCP bearer guard while Auth Service answers `auth_status`,
/// with `auth_retry_after` when given. Returns the gateway status, its Retry-After, whether
/// it set WWW-Authenticate, and the body. Request spans are recorded when a subscriber is set.
pub(super) async fn sign_in_through_guard(
    auth_status: StatusCode,
    auth_retry_after: Option<&'static str>,
) -> (StatusCode, Option<String>, bool, String) {
    let answer = move || async move {
        let retry_after = auth_retry_after.map(|value| [("retry-after", value)]);
        (auth_status, retry_after, "")
    };
    let auth_app = Router::new().route("/v1/verify", post(answer));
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
    let gateway = crate::error_reply::explain_refusals(gateway);
    let gateway = crate::gateway_request_trace::trace_gateway_requests(gateway);
    let gateway_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let gateway_address = gateway_listener.local_addr().unwrap();
    let gateway_server = tokio::spawn(axum::serve(gateway_listener, gateway).into_future());
    let response = crate::gateway_observability::request(
        &reqwest::Client::new(),
        reqwest::Method::GET,
        format!("http://{gateway_address}/mcp"),
    )
    .header("authorization", "Bearer test-token")
    .send()
    .await
    .unwrap();
    let status = response.status();
    let retry_after = response
        .headers()
        .get("retry-after")
        .map(|value| value.to_str().unwrap().to_owned());
    let challenge = response.headers().contains_key("www-authenticate");
    let body = response.text().await.unwrap();
    gateway_server.abort();
    auth_server.abort();
    (status, retry_after, challenge, body)
}
