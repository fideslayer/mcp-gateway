use std::{
    collections::HashMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
    response::Response,
    routing::post,
};
use reqwest::Url;

/// Fake Auth0 on loopback: records the revoke form and answers with `status`.
pub(super) async fn fake_auth0(status: StatusCode) -> (String, Arc<Mutex<Option<String>>>) {
    fake_auth0_with_body(status, r#"{"error":"upstream"}"#).await
}

/// Like `fake_auth0`, with a chosen JSON body.
pub(super) async fn fake_auth0_with_body(
    status: StatusCode,
    body: &'static str,
) -> (String, Arc<Mutex<Option<String>>>) {
    fake_auth0_reply(status, "application/json", body).await
}

/// Like `fake_auth0_with_body`, with a chosen Content-Type.
pub(super) async fn fake_auth0_reply(
    status: StatusCode,
    content_type: &'static str,
    body: &'static str,
) -> (String, Arc<Mutex<Option<String>>>) {
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/oauth/revoke",
        post(move |form: String| async move {
            *captured.lock().unwrap() = Some(form);
            (status, [(CONTENT_TYPE, content_type)], body)
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/"), seen)
}

pub(super) fn revoke_request(body: &'static str) -> Request<Body> {
    Request::post("/oauth/revoke")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap()
}

pub(super) fn forwarded(seen: &Arc<Mutex<Option<String>>>) -> HashMap<String, String> {
    let form = seen.lock().unwrap().take().unwrap();
    Url::parse(&format!("http://x/?{form}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
}

/// Asserts the 502 status and the `temporarily_unavailable` body.
pub(super) async fn assert_temporarily_unavailable(response: Response) {
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({ "error": "temporarily_unavailable" })
    );
}
