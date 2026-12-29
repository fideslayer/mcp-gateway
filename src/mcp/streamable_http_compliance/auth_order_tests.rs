use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;
use crate::auth::fake_auth_service_test_support::fake_auth_service;
use crate::auth::{McpBearerTokenValidator, authenticate_mcp_request};

/// A 16 MiB body in 8 KiB chunks. Each chunk the server polls bumps `polls`.
fn counting_body(polls: &Arc<AtomicUsize>) -> Body {
    let polls = polls.clone();
    let chunks = (0..2048).map(move |_| {
        polls.fetch_add(1, Ordering::SeqCst);
        Ok::<_, std::io::Error>(axum::body::Bytes::from(vec![b' '; 8192]))
    });
    Body::from_stream(futures_util::stream::iter(chunks))
}

fn large_post(polls: &Arc<AtomicUsize>, bearer: Option<&str>) -> Request<Body> {
    let mut builder = Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, ACCEPT_BOTH)
        .header("content-type", "application/json");
    if let Some(token) = bearer {
        builder = builder.header("authorization", token);
    }
    builder.body(counting_body(polls)).unwrap()
}

/// Sends through the production order of main.rs: sign-in wraps the MCP routes.
async fn send(validator: McpBearerTokenValidator, request: Request<Body>) -> StatusCode {
    let state = test_state();
    crate::gateway_routes()
        .merge(mcp_routes(
            state.clone(),
            vec!["localhost".to_owned()],
            vec![],
        ))
        .with_state(state)
        .layer(axum::middleware::from_fn_with_state(
            Arc::new(validator),
            authenticate_mcp_request,
        ))
        .oneshot(request)
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn large_post_without_a_token_is_refused_before_the_body_is_read() {
    let state = test_state();
    let validator = McpBearerTokenValidator::from_config(&state.config, state.client.clone());
    let polls = Arc::new(AtomicUsize::new(0));
    let status = send(validator, large_post(&polls, None)).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        polls.load(Ordering::SeqCst),
        0,
        "the body was read before sign-in"
    );
}

#[tokio::test]
async fn large_post_with_a_rejected_token_is_refused_before_the_body_is_read() {
    let (auth_url, auth_server) = fake_auth_service(401, None).await;
    let state = test_state();
    let mut config = state.config.clone();
    config.auth_service_url = auth_url;
    let validator = McpBearerTokenValidator::from_config(&config, state.client.clone());
    let polls = Arc::new(AtomicUsize::new(0));

    let status = send(validator, large_post(&polls, Some("Bearer bad-token"))).await;
    auth_server.abort();

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        polls.load(Ordering::SeqCst),
        0,
        "the body was read before sign-in"
    );
}

/// Control: with a principal and no sign-in check, the guard reads the body up to its limit.
#[tokio::test]
async fn control_large_post_with_a_principal_is_read_by_the_guard() {
    let polls = Arc::new(AtomicUsize::new(0));
    let mut request = large_post(&polls, None);
    request.extensions_mut().insert(principal());

    let status = mcp_app().oneshot(request).await.unwrap().status();

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(
        polls.load(Ordering::SeqCst) > 0,
        "the guard did not read the body"
    );
}
