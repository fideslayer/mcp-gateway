use std::{
    future::IntoFuture,
    io,
    sync::{Arc, Mutex},
};

use axum::{Router, body::Body, http::StatusCode, response::Response, routing::post};

use super::{
    McpBearerTokenValidator,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

fn verified_authentication_service_response() -> AuthenticationServiceVerificationResponse {
    AuthenticationServiceVerificationResponse {
        user_id: "auth0|ofek".into(),
        workspace_ids: vec!["workspace-main".into()],
        scopes: vec!["fideslayer:read".into()],
        _requested_capabilities: vec![],
        effective_capabilities: vec![],
        _can_request_write: false,
    }
}

#[test]
fn creates_authenticated_mcp_principal_for_requested_workspace() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "workspace-main".parse().unwrap(),
    );

    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .expect("verified workspace member");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id.as_deref(), Some("workspace-main"));
}

#[test]
fn creates_workspace_discovery_principal_without_a_workspace_header() {
    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &http::HeaderMap::new(),
        "fideslayer:read",
    )
    .expect("authenticated discovery request");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id, None);
    assert_eq!(principal.workspace_ids, ["workspace-main"]);
}

#[test]
fn rejects_workspace_not_granted_by_authentication_service() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "other-workspace".parse().unwrap(),
    );

    let error = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .unwrap_err();

    assert_eq!(error, "workspace access denied");
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl io::Write for LogBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
    type Writer = LogBuffer;

    fn make_writer(&'a self) -> LogBuffer {
        self.clone()
    }
}

/// Runs one verify call against a fake auth service that answers `status`.
/// Returns the validation result and the captured log output.
async fn reject_with_verify_status(
    status: StatusCode,
    location: Option<&'static str>,
) -> (Result<(), &'static str>, String) {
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
    let output = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    (result, output)
}

#[tokio::test]
async fn logs_redirect_hop_without_secrets_and_still_rejects_token() {
    let (result, logs) = reject_with_verify_status(
        StatusCode::TEMPORARY_REDIRECT,
        Some("https://hop.example/login?code=abc123"),
    )
    .await;

    assert_eq!(result, Err("token rejected"));
    assert_eq!(logs.matches("WARN").count(), 1);
    assert!(logs.contains("status=307"), "{logs}");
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

    assert_eq!(result, Err("token rejected"));
    assert_eq!(logs.matches("WARN").count(), 1);
    assert!(logs.contains("status=401"), "{logs}");
    assert!(logs.contains("location=-"), "{logs}");
    assert!(!logs.contains("test-token"), "{logs}");
    assert!(!logs.contains("secret-body"), "{logs}");
}
