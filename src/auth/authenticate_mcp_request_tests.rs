use axum::http::StatusCode;
use opentelemetry::trace::{Status, TracerProvider as _};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use tracing_subscriber::layer::SubscriberExt;

use super::authenticate_mcp_request_test_support::sign_in_through_guard;

#[tokio::test]
async fn an_undocumented_verify_status_answers_503_without_a_challenge() {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let layer = tracing_opentelemetry::layer().with_tracer(provider.tracer("test"));
    let _subscriber = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
    for status in [301, 302, 307, 400, 404, 411, 422, 502] {
        let status = StatusCode::from_u16(status).unwrap();
        let (answer, retry_after, challenge, body) = sign_in_through_guard(status, None).await;
        assert!(body.contains("We could not check your sign-in"), "{body}");
        assert_eq!(answer, StatusCode::SERVICE_UNAVAILABLE, "{status}");
        assert_eq!(retry_after.as_deref(), Some("5"), "{status}");
        assert!(!challenge, "{status}: no WWW-Authenticate on an outage");
    }
    provider.force_flush().unwrap();
    let spans = exporter.get_finished_spans().unwrap();
    let requests: Vec<_> = spans.iter().filter(|span| span.name == "request").collect();
    assert_eq!(requests.len(), 8);
    // The 5xx response overwrites the marked description, so only the Error status is checked.
    for span in requests {
        assert!(
            matches!(span.status, Status::Error { .. }),
            "{:?}",
            span.status
        );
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
