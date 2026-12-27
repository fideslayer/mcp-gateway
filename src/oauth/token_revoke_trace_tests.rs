use std::sync::Arc;

use axum::{body::to_bytes, http::StatusCode, response::Response};
use serde_json::Value;

use super::{
    oauth_request_test_support::send,
    oauth_test_state::oauth_test_state,
    token_revoke_test_support::{fake_auth0, revoke_request},
};
use crate::auth::log_buffer_test_support::LogBuffer;

async fn revoke_at(auth0: String) -> Response {
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;
    send(&state, revoke_request("token=rt")).await
}

/// No trace export is set up here, so each code is a random one.
#[tokio::test]
async fn the_cause_log_carries_the_trace_code_of_the_reply() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let (broken, _seen) = fake_auth0(StatusCode::SERVICE_UNAVAILABLE).await;

    for (auth0, reason) in [
        (broken, "upstream_5xx"),
        ("http://127.0.0.1:1/".to_owned(), "unreachable"),
    ] {
        let response = revoke_at(auth0).await;

        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        let code = body["trace_id"].as_str().unwrap();
        let logs = logs.contents();
        let line = logs.lines().find(|line| line.contains(reason)).unwrap();
        assert!(line.contains(code), "{code}: {line}");
    }
}

/// A reply that ends before the length it announced.
#[tokio::test]
async fn an_unreadable_upstream_body_is_logged_with_the_trace_code_of_the_reply() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let auth0 = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = socket.read(&mut [0; 4096]).await;
            let cut = b"HTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\n{";
            let _ = socket.write_all(cut).await;
        }
    });

    let response = revoke_at(auth0).await;

    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    let code = body["trace_id"].as_str().unwrap();
    let logs = logs.contents();
    let line = logs.lines().find(|line| line.contains("body_unreadable"));
    assert!(line.is_some_and(|line| line.contains(code)), "{logs}");
}
