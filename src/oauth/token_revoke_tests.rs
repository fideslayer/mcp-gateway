use std::{
    collections::HashMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
    routing::post,
};
use reqwest::Url;

use super::{oauth_request_test_support::send, oauth_test_state::oauth_test_state};

/// Fake Auth0 on loopback: records the revoke form and answers with `status`.
async fn fake_auth0(status: StatusCode) -> (String, Arc<Mutex<Option<String>>>) {
    let seen = Arc::new(Mutex::new(None));
    let captured = seen.clone();
    let app = Router::new().route(
        "/oauth/revoke",
        post(move |form: String| async move {
            *captured.lock().unwrap() = Some(form);
            (
                status,
                [(CONTENT_TYPE, "application/json")],
                r#"{"error":"upstream"}"#,
            )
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

fn forwarded(seen: &Arc<Mutex<Option<String>>>) -> HashMap<String, String> {
    let form = seen.lock().unwrap().take().unwrap();
    Url::parse(&format!("http://x/?{form}"))
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
}

#[tokio::test]
async fn rejects_a_revocation_without_token() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, revoke_request("token_type_hint=refresh_token")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_an_empty_token() {
    let state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    let response = send(&state, revoke_request("token=")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_duplicate_token_fields() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=first&token=second")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(seen.lock().unwrap().is_none());
}

/// Asserts the 502 status and the `temporarily_unavailable` body.
async fn assert_temporarily_unavailable(response: axum::response::Response) {
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({ "error": "temporarily_unavailable" })
    );
}

#[tokio::test]
async fn answers_503_when_the_shared_client_is_not_configured() {
    let state = oauth_test_state("https://mcp.example", None);
    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn forwards_only_the_token_hint_and_the_configured_client() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(
        &state,
        revoke_request(
            "token=rt&token_type_hint=refresh_token&client_id=sent-by-client&client_secret=leak&audience=other-api",
        ),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let fields = forwarded(&seen);
    assert_eq!(fields.len(), 3);
    assert_eq!(fields["token"], "rt");
    assert_eq!(fields["token_type_hint"], "refresh_token");
    assert_eq!(fields["client_id"], "shared-public-client");
}

#[tokio::test]
async fn drops_a_token_type_hint_other_than_refresh_or_access_token() {
    let (auth0, seen) = fake_auth0(StatusCode::OK).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    send(&state, revoke_request("token=rt&token_type_hint=id_token")).await;

    assert!(!forwarded(&seen).contains_key("token_type_hint"));
}

#[tokio::test]
async fn upstream_400_is_answered_as_200_with_an_empty_body() {
    let (auth0, _seen) = fake_auth0(StatusCode::BAD_REQUEST).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=already-revoked")).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(body.is_empty());
}

#[tokio::test]
async fn upstream_401_is_passed_through() {
    let (auth0, _seen) = fake_auth0(StatusCode::UNAUTHORIZED).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=rt")).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn upstream_5xx_is_answered_as_502() {
    let (auth0, _seen) = fake_auth0(StatusCode::SERVICE_UNAVAILABLE).await;
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = auth0;

    let response = send(&state, revoke_request("token=rt")).await;

    assert_temporarily_unavailable(response).await;
}

#[tokio::test]
async fn unreachable_upstream_is_answered_as_502() {
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server = "http://127.0.0.1:1/".into();

    let response = send(&state, revoke_request("token=rt")).await;

    assert_temporarily_unavailable(response).await;
}
