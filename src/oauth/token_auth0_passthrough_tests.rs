use std::{
    collections::HashMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header::CONTENT_TYPE},
    routing::post,
};
use reqwest::Url;

use super::{oauth_request_test_support::send, oauth_test_state::oauth_test_state};

/// Fake Auth0 on loopback: records the form it received and answers 400 with a JSON body.
async fn fake_auth0() -> (String, Arc<Mutex<Option<String>>>) {
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/oauth/token",
        post(move |form: String| async move {
            *captured.lock().unwrap() = Some(form);
            (
                StatusCode::BAD_REQUEST,
                [(CONTENT_TYPE, "application/json")],
                r#"{"error":"invalid_grant"}"#,
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/"), seen)
}

#[tokio::test]
async fn forwards_the_rewritten_form_and_returns_auth0_status_and_body() {
    let (auth0, seen) = fake_auth0().await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(
        &state,
        Request::post("/oauth/token")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(
                "grant_type=authorization_code&code=auth-code&client_id=sent-by-client&redirect_uri=http%3A%2F%2Flocalhost%3A1%2Fcb&code_verifier=verifier-value",
            ))
            .unwrap(),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&body[..], br#"{"error":"invalid_grant"}"#);
    let form = seen.lock().unwrap().take().unwrap();
    let fields: HashMap<String, String> = Url::parse(&format!("http://x/?{form}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(fields["client_id"], "shared-public-client");
    assert_eq!(fields["redirect_uri"], "https://mcp.example/oauth/callback");
    assert_eq!(fields["code_verifier"], "verifier-value");
    assert_eq!(fields["code"], "auth-code");
}
