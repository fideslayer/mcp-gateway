use super::*;

#[tokio::test]
async fn production_router_serves_mcp_next_to_the_mcp_relative_metadata_route() {
    let state = test_state();
    let app = crate::gateway_routes()
        .merge(mcp_routes(
            state.clone(),
            vec!["localhost".to_owned()],
            vec![],
        ))
        .with_state(state);

    let metadata = app
        .clone()
        .oneshot(
            Request::get("/mcp/.well-known/oauth-protected-resource")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let mcp = app
        .oneshot(post_request(
            &initialize_request(1, "2025-06-18").to_string(),
            &[],
        ))
        .await
        .unwrap();

    assert_eq!(metadata.status(), StatusCode::OK);
    assert_eq!(mcp.status(), StatusCode::OK);
}

#[tokio::test]
async fn unauthenticated_malformed_post_is_rejected_with_401_before_the_json_rpc_guard() {
    let state = crate::main_tests::test_state();
    let validator = std::sync::Arc::new(crate::auth::McpBearerTokenValidator::from_config(
        &state.config,
        state.client.clone(),
    ));
    let app = crate::gateway_routes()
        .merge(mcp_routes(
            state.clone(),
            vec!["localhost".to_owned()],
            vec![],
        ))
        .with_state(state)
        .layer(axum::middleware::from_fn_with_state(
            validator,
            crate::auth::authenticate_mcp_request,
        ));

    let request = post_request_without_principal("{not json");
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

fn post_request_without_principal(body: &str) -> Request<Body> {
    Request::post("/mcp")
        .header("host", "localhost")
        .header(ACCEPT, ACCEPT_BOTH)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap()
}

#[tokio::test]
async fn non_json_post_to_an_unknown_address_is_not_found() {
    let state = test_state();
    let app = crate::gateway_routes()
        .merge(mcp_routes(
            state.clone(),
            vec!["localhost".to_owned()],
            vec![],
        ))
        .with_state(state);

    let response = app
        .oneshot(
            Request::post("/unknown")
                .body(Body::from("{not json"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
