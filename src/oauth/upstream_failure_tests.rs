//! Failed upstream calls of both OAuth proxies: the log names the cause and the trace code.

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::super::{
    oauth_request_test_support::send,
    oauth_test_state::{oauth_test_state, use_issuer},
};
use crate::auth::log_buffer_test_support::LogBuffer;

const PATHS: [&str; 2] = ["/oauth/token", "/oauth/revoke"];

/// A loopback upstream that sends `reply` to every request, then closes.
async fn upstream(reply: &'static str) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = socket.read(&mut [0; 4096]).await;
            let _ = socket.write_all(reply.as_bytes()).await;
        }
    });
    format!("http://{address}/")
}

/// The status and body of the reply, and the log line that contains `words`.
async fn call(path: &str, issuer: String, words: &str) -> (StatusCode, String, String) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    use_issuer(&mut state, issuer);
    let form = "grant_type=refresh_token&refresh_token=secret-rt&token=secret-rt";
    let request = Request::post(path)
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(form))
        .unwrap();

    let response = send(&state, request).await;

    let status = response.status();
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    let logs = logs.contents();
    assert!(!logs.contains("secret-rt"), "{logs}");
    let line = logs.lines().find(|line| line.contains(words));
    let line = line.unwrap_or_else(|| panic!("{path}: {logs}")).to_owned();
    (status, String::from_utf8(body.into()).unwrap(), line)
}

#[tokio::test]
async fn a_transport_error_is_logged_with_its_kind_and_the_code_of_the_reply() {
    let cut = upstream("HTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\n{").await;
    for path in PATHS {
        for (issuer, reason) in [
            ("http://127.0.0.1:1/", "unreachable"),
            (&cut, "body_unreadable"),
        ] {
            let (status, body, line) = call(path, issuer.to_owned(), "upstream failed").await;

            assert_eq!(status, StatusCode::BAD_GATEWAY);
            let body: Value = serde_json::from_str(&body).unwrap();
            assert!(line.contains(body["trace_id"].as_str().unwrap()), "{line}");
            assert!(line.contains(reason), "{line}");
            assert!(line.contains("error_kind="), "{line}");
        }
    }
}

#[tokio::test]
async fn a_relayed_refusal_stays_unchanged_and_is_logged_with_a_trace_code() {
    let reply = "HTTP/1.1 401 Unauthorized\r\nconnection: close\r\ncontent-length: 26\r\n\r\n{\"error\":\"invalid_client\"}";
    let issuer = upstream(reply).await;
    for path in PATHS {
        let (status, body, line) = call(path, issuer.clone(), "rejected upstream").await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body, "{\"error\":\"invalid_client\"}");
        assert!(line.contains("trace_code="), "{line}");
        assert!(line.contains("upstream_error=invalid_client"), "{line}");
    }
}

#[tokio::test]
async fn a_relayed_server_error_is_logged_as_an_error_not_a_refusal() {
    let reply = "HTTP/1.1 503 Service Unavailable\r\nconnection: close\r\ncontent-length: 24\r\n\r\n{\"error\":\"server_error\"}";
    let issuer = upstream(reply).await;
    let (status, _, line) = call("/oauth/token", issuer, "rejected upstream").await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(line.contains("ERROR"), "{line}");
}
