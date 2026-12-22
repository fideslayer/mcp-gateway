use axum::{Router, response::Redirect, routing::get};
use std::{
    future::IntoFuture,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

#[tokio::test]
async fn never_sends_credentials_to_redirect_targets() {
    let hits = Arc::new(AtomicUsize::new(0));
    let captured = hits.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let target = format!("http://{address}/target");
    let app = Router::new()
        .route(
            "/redirect",
            get(move || async move { Redirect::temporary(&target) }),
        )
        .route(
            "/target",
            get(move || async move {
                captured.fetch_add(1, Ordering::SeqCst);
                "unexpected"
            }),
        );
    let server = tokio::spawn(axum::serve(listener, app).into_future());
    let response = super::build()
        .unwrap()
        .get(format!("http://{address}/redirect"))
        .bearer_auth("test-token")
        .header("x-mcp-api-key", "internal-test-key")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), reqwest::StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(hits.load(Ordering::SeqCst), 0);
    server.abort();
}

#[tokio::test]
async fn names_a_request_that_cannot_be_built_or_is_cut_off() {
    let client = reqwest::Client::new();
    let built = client
        .get("http://127.0.0.1:1")
        .header("x-key", "line\nbreak")
        .send()
        .await;
    assert_eq!(super::transport_error_kind(&built.unwrap_err()), "builder");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { drop(listener.accept().await) });
    let cut = client.get(url).send().await;
    assert_eq!(super::transport_error_kind(&cut.unwrap_err()), "request");
}
