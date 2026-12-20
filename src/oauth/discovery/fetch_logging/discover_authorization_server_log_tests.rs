use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
};

use opentelemetry::{global, propagation::TextMapCompositePropagator, trace::TracerProvider as _};
use opentelemetry_sdk::{propagation::TraceContextPropagator, trace::SdkTracerProvider};
use tracing::Instrument;
use tracing_subscriber::layer::SubscriberExt;

use crate::auth::log_buffer_test_support::LogBuffer;
use crate::oauth::discovery::discover_authorization_server::{DiscoveredEndpoints, discover};
use crate::oauth::oauth_discovery_test_support::UNREACHABLE_AUTH_SERVICE;
use crate::oauth::oauth_test_state::{oauth_test_state, use_issuer};

const SERVER_ERROR: &str =
    "HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
/// Declares 500 bytes and sends only the first few, then closes the socket.
const TRUNCATED: &str =
    "HTTP/1.1 200 OK\r\ncontent-length: 500\r\nconnection: close\r\n\r\n{\"auth";

/// Sets the global trace-context propagator for one test. On drop it puts an empty propagator, which injects nothing like the default back,
/// because the OpenTelemetry API cannot hand out the previous propagator.
struct PropagatorGuard;

impl PropagatorGuard {
    fn install() -> Self {
        global::set_text_map_propagator(TraceContextPropagator::new());
        Self
    }
}

impl Drop for PropagatorGuard {
    fn drop(&mut self) {
        global::set_text_map_propagator(TextMapCompositePropagator::new(Vec::new()));
    }
}

/// Loopback server on a raw socket. It records the request head and writes `reply` verbatim.
fn raw_idp(reply: &'static str) -> (String, Arc<Mutex<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(String::new()));
    let recorded = seen.clone();
    std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = [0_u8; 4096];
        let read = socket.read(&mut buffer).unwrap();
        *recorded.lock().unwrap() = String::from_utf8_lossy(&buffer[..read]).into_owned();
        socket.write_all(reply.as_bytes()).unwrap();
    });
    (base, seen)
}

/// Runs one discovery and returns the result and the captured log output.
async fn discover_logged(state: &crate::mcp::AppState) -> (Option<DiscoveredEndpoints>, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let found = discover(state).await;
    let output = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    (found, output)
}

#[tokio::test]
async fn a_failed_send_returns_none_and_logs_only_the_host_and_error_kind() {
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, UNREACHABLE_AUTH_SERVICE);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(logs.contains("reason=connect"), "{logs}");
    assert!(!logs.contains("127.0.0.1:1"), "{logs}");
    assert!(!logs.contains("well-known"), "{logs}");
}

#[tokio::test]
async fn a_body_read_failure_returns_none_and_logs_one_warning() {
    let (base, _seen) = raw_idp(TRUNCATED);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("could not be read"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
}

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

#[tokio::test]
async fn a_non_success_status_returns_none_and_logs_the_host_and_status() {
    let (base, _seen) = raw_idp(SERVER_ERROR);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, base);

    let (found, logs) = discover_logged(&state).await;

    assert_eq!(found, None);
    assert_eq!(logs.matches("WARN").count(), 1, "{logs}");
    assert!(logs.contains("non-success status"), "{logs}");
    assert!(logs.contains("issuer_host=127.0.0.1"), "{logs}");
    assert!(logs.contains("status=500"), "{logs}");
    assert!(!logs.contains("127.0.0.1:"), "{logs}");
    assert!(!logs.contains("well-known"), "{logs}");
}
