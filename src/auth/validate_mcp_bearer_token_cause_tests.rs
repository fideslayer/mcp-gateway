use std::future::IntoFuture;

use axum::{Router, body::Body, http::StatusCode, response::Response, routing::post};

use super::McpBearerTokenValidator;
use crate::auth::log_buffer_test_support::LogBuffer;

/// A fake Auth Service that answers every verify call with `status`. `None` leaves the port closed.
async fn start(status: Option<StatusCode>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let Some(status) = status else {
        return format!("http://{address}");
    };
    let app = Router::new().route(
        "/v1/verify",
        post(move || async move {
            Response::builder()
                .status(status)
                .body(Body::from("secret-body"))
                .unwrap()
        }),
    );
    tokio::spawn(axum::serve(listener, app).into_future());
    format!("http://{address}")
}

/// Runs one verify call and returns the validation result and the captured logs.
async fn validate_against(status: Option<StatusCode>) -> (Result<(), &'static str>, String) {
    let validator = McpBearerTokenValidator {
        auth_service_url: start(status).await,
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
    let result = validator.validate_mcp_bearer_token(&headers).await;
    (result.map(|_| ()), logs.contents())
}

fn assert_no_secrets(logs: &str) {
    assert!(!logs.contains("test-token"), "{logs}");
    assert!(!logs.contains("test-service-key"), "{logs}");
    assert!(!logs.contains("secret-body"), "{logs}");
}

#[tokio::test]
async fn transport_failure_logs_error_with_reason() {
    let (result, logs) = validate_against(None).await;
    assert_eq!(result, Err("authentication service unavailable"));
    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert!(logs.contains("call=\"verify\""), "{logs}");
    assert!(logs.contains("reason=\"connect\""), "{logs}");
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn undecodable_body_logs_error_with_reason_and_status() {
    let (result, logs) = validate_against(Some(StatusCode::OK)).await;
    assert_eq!(result, Err("authentication service unavailable"));
    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert!(logs.contains("reason=\"decode\""), "{logs}");
    assert!(logs.contains("status=200"), "{logs}");
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn server_error_status_logs_error_and_still_rejects_token() {
    let (result, logs) = validate_against(Some(StatusCode::SERVICE_UNAVAILABLE)).await;
    assert_eq!(result, Err("token rejected"));
    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert!(logs.contains("status=503"), "{logs}");
    assert_no_secrets(&logs);
}
