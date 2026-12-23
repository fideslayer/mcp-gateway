use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
};

use opentelemetry::{global, propagation::TextMapCompositePropagator};
use opentelemetry_sdk::propagation::TraceContextPropagator;

use crate::auth::log_buffer_test_support::LogBuffer;
use crate::oauth::discovery::discover_authorization_server::{DiscoveredEndpoints, discover};

pub(super) const SERVER_ERROR: &str =
    "HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";

/// Sets the global trace-context propagator for one test. On drop it puts an empty propagator, which injects nothing like the default back,
/// because the OpenTelemetry API cannot hand out the previous propagator.
pub(super) struct PropagatorGuard;

impl PropagatorGuard {
    pub(super) fn install() -> Self {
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
pub(super) fn raw_idp(reply: &'static str) -> (String, Arc<Mutex<String>>) {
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
pub(super) async fn discover_logged(
    state: &crate::mcp::AppState,
) -> (Option<DiscoveredEndpoints>, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let found = discover(state).await;
    let output = logs.contents();
    (found, output)
}
