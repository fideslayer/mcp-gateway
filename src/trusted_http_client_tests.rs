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
