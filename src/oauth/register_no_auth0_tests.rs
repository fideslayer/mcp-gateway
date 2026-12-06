use std::sync::Arc;

use axum::{body::Body, http::Request};

use super::{oauth_request_test_support::send, oauth_test_state::oauth_test_state};

#[tokio::test]
async fn registration_never_connects_to_the_authorization_server() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut state = oauth_test_state("https://mcp.example", Some("shared-public-client"));
    Arc::make_mut(&mut state).config.authorization_server =
        format!("http://{}/", listener.local_addr().unwrap());

    let response = send(
        &state,
        Request::post("/register")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"redirect_uris":["http://localhost:51234/callback"]}"#,
            ))
            .unwrap(),
    )
    .await;

    assert_eq!(response.status(), axum::http::StatusCode::CREATED);
    assert!(
        listener.accept().is_err(),
        "register must not contact Auth0"
    );
}
