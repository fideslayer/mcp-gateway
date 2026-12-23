use std::{
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    routing::post,
};
use opentelemetry::trace::TraceContextExt;
use opentelemetry::{global, trace::TracerProvider as _};
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::oauth_request_test_support::send;
use super::oauth_test_state::{oauth_test_state, use_issuer};

fn token_request(body: &'static str) -> Request<Body> {
    Request::post("/oauth/token")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn rejects_a_token_request_without_grant_type() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, token_request("code=auth-code")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = send(&state, token_request("grant_type=authorization_code")).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

/// Fake token endpoint on loopback: records the `traceparent` it received.
async fn fake_token_endpoint() -> (String, Arc<Mutex<Option<String>>>) {
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/oauth/token",
        post(move |headers: HeaderMap| async move {
            *captured.lock().unwrap() = headers
                .get("traceparent")
                .map(|value| value.to_str().unwrap().to_owned());
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/"), seen)
}

#[tokio::test]
async fn sends_the_request_trace_to_the_token_endpoint() {
    global::set_text_map_propagator(TraceContextPropagator::new());
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);
    let (token_endpoint, traceparent) = fake_token_endpoint().await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, token_endpoint);
    let span = tracing::info_span!("request");
    let trace_id = span.context().span().span_context().trace_id();

    send(&state, token_request("grant_type=authorization_code"))
        .instrument(span)
        .await;

    let header = traceparent.lock().unwrap().take().unwrap();
    assert!(header.starts_with(&format!("00-{trace_id}-")), "{header}");
}
