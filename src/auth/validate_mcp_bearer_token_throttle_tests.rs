use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};

use super::McpBearerTokenValidator;
use crate::error_reply::SignInFailure;

#[tokio::test]
async fn a_408_or_429_verify_answer_is_an_outage_not_a_rejected_token() {
    for status in [StatusCode::REQUEST_TIMEOUT, StatusCode::TOO_MANY_REQUESTS] {
        let app = Router::new().route("/v1/verify", post(move || async move { status }));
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
        let result = validator
            .validate_mcp_bearer_token(&headers)
            .await
            .map(|_| ());
        server.abort();
        assert_eq!(
            result,
            Err(SignInFailure::AuthServiceUnavailable { retry_after: 5 }),
            "{status}"
        );
    }
}
