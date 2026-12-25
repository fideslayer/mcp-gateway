use axum::{Router, body::Body, response::Response, routing::post};
use tokio::{net::TcpListener, task::JoinHandle};

/// A fake Auth Service that answers every verify call with `status`; the task serves until aborted.
pub(crate) async fn fake_auth_service(
    status: u16,
    location: Option<&'static str>,
) -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route(
        "/v1/verify",
        post(move || async move {
            let mut builder = Response::builder()
                .status(status)
                .header("server", "fake-edge")
                .header("via", "1.1 fake-hop");
            if let Some(location) = location {
                builder = builder.header("location", location);
            }
            builder.body(Body::from("secret-body")).unwrap()
        }),
    );
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), server)
}

/// An address that nothing listens on: the port is bound, then released.
pub(crate) async fn closed_port_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}
