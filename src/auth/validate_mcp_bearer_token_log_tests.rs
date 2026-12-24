use axum::{Router, body::Body, response::Response, routing::post};

use super::{McpBearerTokenValidator, log_buffer_test_support::LogBuffer};
use crate::error_reply::SignInFailure as Failure;
const UNAVAILABLE: Failure = Failure::AuthServiceUnavailable;
const REDIRECT: &str = "https://hop.example/login?code=abc123";
const HOP: &str = "location=https://hop.example/login";

/// Runs one verify call against a fake Auth Service. `None` leaves the port closed.
async fn reject_with(
    status: Option<u16>,
    location: Option<&'static str>,
) -> (Result<(), Failure>, String) {
    let validator = McpBearerTokenValidator {
        auth_service_url: match status {
            Some(status) => {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let address = listener.local_addr().unwrap();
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
                tokio::spawn(async move { axum::serve(listener, app).await });
                format!("http://{address}")
            }
            None => "http://127.0.0.1:0".to_string(),
        },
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
async fn logs_redirect_hop_as_error_without_secrets_and_still_rejects_token() {
    let (result, logs) = reject_with(Some(307), Some(REDIRECT)).await;
    assert_eq!(result, Err(Failure::TokenRejected));
    assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
    assert_eq!(logs.matches("WARN").count(), 0, "{logs}");
    assert!(logs.contains("status=307"), "{logs}");
    assert!(logs.contains(HOP), "{logs}");
    assert!(logs.contains("server=fake-edge"), "{logs}");
    assert!(logs.contains("via=1.1 fake-hop"), "{logs}");
    assert!(logs.contains("auth_service_host=\"127.0.0.1\""), "{logs}");
    assert!(!logs.contains("abc123"), "{logs}");
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn logs_unauthorized_verify_as_warning_and_still_rejects_token() {
    let (result, logs) = reject_with(Some(401), None).await;
    assert_eq!(result, Err(Failure::TokenRejected));
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert_eq!(logs.matches("ERROR").count(), 0, "{logs}");
    assert!(logs.contains("status=401"), "{logs}");
    assert!(logs.contains("location=-"), "{logs}");
    assert_no_secrets(&logs);
}

#[tokio::test]
async fn failed_verify_calls_log_one_error_with_cause() {
    let cases = [
        (None, UNAVAILABLE, "reason=\"connect\""),
        (Some(200), UNAVAILABLE, "reason=\"decode\" status=200"),
        (Some(503), Failure::TokenRejected, "status=503"),
    ];
    for (status, error, cause) in cases {
        let (result, logs) = reject_with(status, None).await;
        assert_eq!(result, Err(error), "{logs}");
        assert_eq!(logs.matches("ERROR").count(), 1, "{logs}");
        assert!(logs.contains(cause), "{logs}");
        assert_no_secrets(&logs);
    }
}
