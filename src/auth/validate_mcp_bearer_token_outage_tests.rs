use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};

use super::{McpBearerTokenValidator, log_buffer_test_support::LogBuffer};
use crate::error_reply::SignInFailure;

/// Validates one token against `auth_service_url` and returns the result and the logs.
async fn validate_against(auth_service_url: String) -> (Result<(), SignInFailure>, String) {
    let validator = McpBearerTokenValidator {
        auth_service_url,
        auth_service_api_key: "test-service-key".into(),
        required_scope: "fideslayer:read".into(),
        metadata_url: "https://mcp.example/.well-known".into(),
        client: crate::trusted_http_client::build().unwrap(),
    };
    let mut headers = http::HeaderMap::new();
    headers.insert("authorization", "Bearer test-token".parse().unwrap());
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let result = validator
        .validate_mcp_bearer_token(&headers)
        .await
        .map(|_| ());
    (result, logs.contents())
}

#[tokio::test]
async fn a_server_error_or_unreachable_verify_is_an_outage_not_a_rejected_token() {
    let app = Router::new().route("/v1/verify", post(|| async { StatusCode::BAD_GATEWAY }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let (result, _) = validate_against(format!("http://{address}")).await;
    server.abort();
    assert_eq!(
        result,
        Err(SignInFailure::AuthServiceUnavailable { retry_after: 5 })
    );

    // Port 1 refuses the connection, so the verify call fails in the transport.
    let (result, _) = validate_against("http://127.0.0.1:1".into()).await;
    assert_eq!(
        result,
        Err(SignInFailure::AuthServiceUnavailable { retry_after: 5 })
    );
}

#[tokio::test]
async fn logs_the_transport_cause_once_without_the_url() {
    let (_, logs) = validate_against("http://127.0.0.1:1".into()).await;

    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert!(logs.contains("call=\"verify\""), "{logs}");
    assert!(logs.contains("cause=Transport(\"connect\")"), "{logs}");
    assert!(!logs.contains("trace_code"), "{logs}");
    assert!(!logs.contains("127.0.0.1"), "{logs}");
    assert!(!logs.contains("test-token"), "{logs}");
}
