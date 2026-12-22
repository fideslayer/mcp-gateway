use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing::Instrument;
use tracing_subscriber::layer::SubscriberExt;

use super::McpBearerTokenValidator;

#[tokio::test]
async fn verify_post_declares_zero_content_length_and_carries_the_trace() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let fake_edge = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(socket.read_u8().await.unwrap());
        }
        socket
            .write_all(
                b"HTTP/1.1 401 Unauthorized\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        String::from_utf8(head).unwrap().to_ascii_lowercase()
    });
    let validator = McpBearerTokenValidator {
        auth_service_url: format!("http://{address}"),
        auth_service_api_key: "test-service-key".into(),
        required_scope: "fideslayer:read".into(),
        metadata_url: "https://mcp.example/.well-known".into(),
        client: crate::trusted_http_client::build().unwrap(),
    };
    let mut headers = http::HeaderMap::new();
    headers.insert("authorization", "Bearer test-token".parse().unwrap());

    global::set_text_map_propagator(TraceContextPropagator::new());
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);

    let result = validator
        .validate_mcp_bearer_token(&headers)
        .instrument(tracing::info_span!("request"))
        .await;

    assert!(result.is_err());
    let head = fake_edge.await.unwrap();
    assert!(head.starts_with("post /v1/verify "), "{head}");
    assert!(head.contains("\r\ncontent-length: 0\r\n"), "{head}");
    assert!(head.contains("\r\ntraceparent: 00-"), "{head}");
}
