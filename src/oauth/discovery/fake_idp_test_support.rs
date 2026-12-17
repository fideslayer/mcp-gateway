use std::{
    future::IntoFuture,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use axum::{
    Router,
    http::{StatusCode, header::CONTENT_TYPE},
    response::IntoResponse,
    routing::get,
};

pub(crate) struct FakeIdp {
    pub(crate) base: String,
    pub(crate) discovery_hits: Arc<AtomicUsize>,
}

/// Loopback authorization server. `respond` builds the discovery reply from the server's base URL.
pub(crate) async fn fake_idp(respond: fn(&str) -> (StatusCode, String)) -> FakeIdp {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let served_base = base.clone();
    let app = Router::new().route(
        "/.well-known/openid-configuration",
        get(move || {
            let counter = counter.clone();
            let served_base = served_base.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                let (status, body) = respond(&served_base);
                (status, [(CONTENT_TYPE, "application/json")], body).into_response()
            }
        }),
    );
    tokio::spawn(axum::serve(listener, app).into_future());
    FakeIdp {
        base,
        discovery_hits: hits,
    }
}

/// A discovery document whose endpoints live on the fake server.
pub(crate) fn openid_configuration(base: &str) -> (StatusCode, String) {
    (
        StatusCode::OK,
        format!(
            r#"{{"authorization_endpoint":"{base}/idp-authorize","token_endpoint":"{base}/idp-token"}}"#
        ),
    )
}
