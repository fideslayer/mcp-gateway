use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::Instrument;
use tracing_subscriber::layer::SubscriberExt;

use super::discovery_log_test_support::{PropagatorGuard, SERVER_ERROR, raw_idp};
use crate::oauth::discovery::discover_authorization_server::discover;
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

#[tokio::test]
async fn the_discovery_request_carries_the_active_trace_context() {
    let (base, seen) = raw_idp(SERVER_ERROR);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);
    let _propagator = PropagatorGuard::install();
    let provider = SdkTracerProvider::builder().build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _guard = tracing::subscriber::set_default(subscriber);

    let span = tracing::info_span!("discovery_test");
    discover(&state).instrument(span).await;

    let request = seen.lock().unwrap().to_ascii_lowercase();
    assert!(request.contains("traceparent: 00-"), "{request}");
}
