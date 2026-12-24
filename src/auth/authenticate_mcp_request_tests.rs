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
/// it set WWW-Authenticate, and the body.
async fn sign_in_through_guard(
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

#[tokio::test]
async fn an_undocumented_verify_status_answers_503_without_a_challenge() {
    for status in [301, 302, 307, 400, 404, 411, 422, 502] {
        let status = StatusCode::from_u16(status).unwrap();
        let (answer, retry_after, challenge, body) = sign_in_through_guard(status, None).await;
        assert!(body.contains("We could not check your sign-in"), "{body}");
        assert_eq!(answer, StatusCode::SERVICE_UNAVAILABLE, "{status}");
        assert_eq!(retry_after.as_deref(), Some("5"), "{status}");
        assert!(!challenge, "{status}: no WWW-Authenticate on an outage");
    }
}

#[tokio::test]
async fn an_outage_passes_on_a_sane_retry_after_else_5() {
    let cases = [
        ("1", "1"),
        ("60", "60"),
        ("0", "5"),
        ("61", "5"),
        ("1.5", "5"),
        ("Wed, 23 Dec 2026 07:28:00 GMT", "5"),
    ];
    for (sent, expected) in cases {
        let status = StatusCode::SERVICE_UNAVAILABLE;
        let (_, retry_after, _, _) = sign_in_through_guard(status, Some(sent)).await;
        assert_eq!(retry_after.as_deref(), Some(expected), "{sent}");
    }
}

#[tokio::test]
async fn a_refused_token_stays_401_with_a_challenge() {
    for status in [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
        let (answer, retry_after, challenge, _) = sign_in_through_guard(status, None).await;
        assert_eq!(answer, StatusCode::UNAUTHORIZED, "{status}");
        assert!(challenge, "{status}: WWW-Authenticate missing on a refusal");
        assert_eq!(retry_after, None, "{status}: no Retry-After on a refusal");
    }
}
