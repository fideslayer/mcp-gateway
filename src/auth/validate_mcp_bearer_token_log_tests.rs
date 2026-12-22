use std::future::IntoFuture;

use axum::{Router, body::Body, http::StatusCode, response::Response, routing::post};

use super::{
    McpBearerTokenValidator, log_buffer_test_support::LogBuffer,
    validate_mcp_bearer_token::BearerTokenError,
};

/// Runs one verify call against a fake auth service that answers `status`.
/// Returns the validation result and the captured log output.
async fn reject_with_verify_status(
    status: StatusCode,
    location: Option<&'static str>,
) -> (Result<(), BearerTokenError>, String) {
    let app = Router::new().route(
        "/v1/verify",
        post(move || async move {
            let mut builder = Response::builder()
                .status(status)
                .header("server", "fake-edge")
                .header("via", "1.1 fake-hop");
            if let Some(location) = location {
                builder = builder.header("location", location);
            }
            builder.body(Body::from("secret-body")).unwrap()
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let validator = McpBearerTokenValidator {
        auth_service_url: format!("http://{address}"),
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
    server.abort();
    let output = logs.contents();
    (result, output)
}

#[tokio::test]
async fn logs_redirect_hop_without_secrets_as_an_outage() {
    let (result, logs) = reject_with_verify_status(
        StatusCode::TEMPORARY_REDIRECT,
        Some("https://hop.example/login?code=abc123"),
    )
    .await;

    assert_eq!(result, Err(BearerTokenError::ServiceUnavailable(5)));
    assert_eq!(logs.matches("WARN").count(), 1);
    assert!(logs.contains("status=307"), "{logs}");
    assert!(logs.contains("auth service unavailable"), "{logs}");
    assert!(
        logs.contains("location=https://hop.example/login"),
        "{logs}"
    );
    assert!(logs.contains("server=fake-edge"), "{logs}");
    assert!(logs.contains("via=1.1 fake-hop"), "{logs}");
    assert!(logs.contains("auth_service_host=\"127.0.0.1\""), "{logs}");
    assert!(!logs.contains("abc123"), "{logs}");
    assert!(!logs.contains("test-token"), "{logs}");
    assert!(!logs.contains("test-service-key"), "{logs}");
    assert!(!logs.contains("secret-body"), "{logs}");
}

#[tokio::test]
async fn logs_unauthorized_verify_and_still_rejects_token() {
    let (result, logs) = reject_with_verify_status(StatusCode::UNAUTHORIZED, None).await;

    assert_eq!(result, Err(BearerTokenError::Rejected("token rejected")));
    assert_eq!(logs.matches("WARN").count(), 1);
    assert!(logs.contains("status=401"), "{logs}");
    assert!(logs.contains("location=-"), "{logs}");
    assert!(!logs.contains("test-token"), "{logs}");
    assert!(!logs.contains("secret-body"), "{logs}");
}
