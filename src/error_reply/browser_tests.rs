use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    routing::get,
};
use tower::ServiceExt;

use super::{explain_refusals, tests::app};
use crate::auth::log_buffer_test_support::LogBuffer;

pub(super) async fn page_of(app: Router, request: http::request::Builder) -> String {
    let request = request.header(header::ACCEPT, "text/html");
    let response = app.oneshot(request.body(Body::empty()).unwrap()).await;
    let body = to_bytes(response.unwrap().into_body(), 8192).await.unwrap();
    String::from_utf8(body.into()).unwrap()
}

pub(super) fn library_app(text: &'static str) -> Router {
    let reply = move || async move { (StatusCode::BAD_REQUEST, text) };
    explain_refusals(Router::new().route("/mcp", get(reply)))
}

#[tokio::test]
async fn a_browser_is_not_told_to_change_a_header_or_a_body() {
    let library = library_app("Failed to deserialize query string: x");
    for (app, request) in [
        (library, Request::get("/mcp")),
        (app(), Request::post("/oauth/token")),
    ] {
        let body = page_of(app, request).await;

        assert!(body.contains("Connect again from the app."), "{body}");
        assert!(!body.contains("Content-Type"), "{body}");
        assert!(!body.contains("address query"), "{body}");
    }
}

#[tokio::test]
async fn the_log_names_a_library_cause_and_never_repeats_an_unlisted_one() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    page_of(
        library_app("Forbidden: Origin header"),
        Request::get("/mcp"),
    )
    .await;
    page_of(library_app("secret-value"), Request::get("/mcp")).await;

    let logs = logs.contents();
    assert!(logs.contains("from this origin"), "{logs}");
    assert!(logs.contains("unlisted library cause"), "{logs}");
    assert!(!logs.contains("secret-value"), "{logs}");
}
