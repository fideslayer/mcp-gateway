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

/// Fake Auth0 on loopback: records the revoke form and answers 200 with an empty body,
/// as Auth0 does for tokens it does not know.
async fn fake_auth0() -> (String, Arc<Mutex<Option<String>>>) {
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/oauth/revoke",
        post(move |form: String| async move {
            *captured.lock().unwrap() = Some(form);
            StatusCode::OK
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    (format!("http://{address}/"), seen)
}

fn revoke_request(body: &'static str) -> Request<Body> {
    Request::post("/oauth/revoke")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn rejects_a_revocation_without_token() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, revoke_request("token_type_hint=refresh_token")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn forwards_the_token_with_the_configured_client_and_answers_200() {
    let (auth0, seen) = fake_auth0().await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(
        &state,
        revoke_request(
            "token=unknown-or-live-token&token_type_hint=refresh_token&client_id=sent-by-client",
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let form = seen.lock().unwrap().take().unwrap();
    let fields: HashMap<String, String> = Url::parse(&format!("http://x/?{form}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(fields["token"], "unknown-or-live-token");
    assert_eq!(fields["token_type_hint"], "refresh_token");
    assert_eq!(fields["client_id"], "shared-public-client");
}
