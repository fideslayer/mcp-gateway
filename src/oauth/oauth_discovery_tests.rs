use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{
        Request, Response, StatusCode,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, WWW_AUTHENTICATE},
    },
    middleware,
    routing::post,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::json;
use tower::ServiceExt;

use super::oauth_test_state::oauth_test_state;
use crate::{
    auth::{McpBearerTokenValidator, authenticate_mcp_request},
    mcp::{AppState, McpGateway, streamable_http_config},
};

const RESOURCE: &str = "https://mcp.example/mcp";
const ORIGIN_METADATA_URL: &str = "https://mcp.example/.well-known/oauth-protected-resource";
const UNREACHABLE_AUTH_SERVICE: &str = "http://127.0.0.1:1";
const TOOLS_LIST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;

/// Mirrors the production composition in `main`: routes, then the MCP service, then auth.
fn gateway_app(auth_service_url: &str) -> Router {
    let mut state = (*oauth_test_state(RESOURCE, Some("gateway-client"))).clone();
    state.config.resource_metadata_url = ORIGIN_METADATA_URL.into();
    state.config.auth_service_url = auth_service_url.into();
    let state: Arc<AppState> = Arc::new(state);
    let validator = Arc::new(McpBearerTokenValidator::from_config(
        &state.config,
        state.client.clone(),
    ));
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        NeverSessionManager::default().into(),
        streamable_http_config(vec!["localhost".into()], vec![]),
    );
    crate::gateway_routes()
        .nest_service("/mcp", mcp_service)
        .with_state(state)
        .layer(middleware::from_fn_with_state(
            validator,
            authenticate_mcp_request,
        ))
}

async fn rejecting_auth_service_url() -> String {
    let app = Router::new().route("/v1/verify", post(|| async { StatusCode::UNAUTHORIZED }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

async fn post_mcp(app: Router, path: &str, bearer: Option<&str>) -> Response<Body> {
    let mut request = Request::post(path)
        .header(CONTENT_TYPE, "application/json")
        .header(ACCEPT, "application/json, text/event-stream");
    if let Some(token) = bearer {
        request = request.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    app.oneshot(request.body(Body::from(TOOLS_LIST)).unwrap())
        .await
        .unwrap()
}

async fn fetch(app: Router, path: &str) -> Response<Body> {
    app.oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn json_body(response: Response<Body>) -> serde_json::Value {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn missing_bearer_returns_401_with_resource_metadata_challenge() {
    let response = post_mcp(gateway_app(UNREACHABLE_AUTH_SERVICE), "/mcp", None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[WWW_AUTHENTICATE].to_str().unwrap(),
        format!("Bearer resource_metadata=\"{ORIGIN_METADATA_URL}\"")
    );
}

#[tokio::test]
async fn invalid_bearer_returns_401_with_resource_metadata_challenge() {
    let auth_url = rejecting_auth_service_url().await;
    let response = post_mcp(gateway_app(&auth_url), "/mcp", Some("not-a-real-token")).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[WWW_AUTHENTICATE].to_str().unwrap(),
        format!("Bearer resource_metadata=\"{ORIGIN_METADATA_URL}\"")
    );
}

#[tokio::test]
async fn no_mcp_path_reaches_tools_without_a_bearer_token() {
    for path in [
        "/mcp",
        "/mcp/",
        "/mcp/anything",
        "/mcp/.well-known/x",
        "/mcp/.well-known/../x",
        "/mcp/.well-known/oauth-protected-resource/",
        "/mcp/.well-known/oauth-protected-resource",
    ] {
        let response = post_mcp(gateway_app(UNREACHABLE_AUTH_SERVICE), path, None).await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "path {path}");
    }
    let metadata = fetch(
        gateway_app(UNREACHABLE_AUTH_SERVICE),
        "/mcp/.well-known/oauth-protected-resource",
    )
    .await;
    assert_eq!(metadata.status(), StatusCode::OK);
}

#[tokio::test]
async fn challenge_url_and_suffix_url_serve_the_same_protected_resource_metadata() {
    let app = gateway_app(UNREACHABLE_AUTH_SERVICE);
    let challenged = fetch(app.clone(), "/.well-known/oauth-protected-resource").await;
    assert_eq!(challenged.status(), StatusCode::OK);
    let root = json_body(challenged).await;
    let suffix = json_body(fetch(app, "/.well-known/oauth-protected-resource/mcp").await).await;

    assert_eq!(suffix, root);
    assert_eq!(
        root,
        json!({
            "resource": RESOURCE,
            "authorization_servers": ["https://mcp.example/mcp"],
            "scopes_supported": ["fideslayer:read", "fideslayer:write"],
        })
    );
}

#[tokio::test]
async fn protected_resource_metadata_matches_authorization_server_metadata() {
    let app = gateway_app(UNREACHABLE_AUTH_SERVICE);
    let resource =
        json_body(fetch(app.clone(), "/.well-known/oauth-protected-resource").await).await;
    let server = json_body(fetch(app, "/.well-known/oauth-authorization-server").await).await;

    let issuer = server["issuer"].as_str().unwrap();
    assert_eq!(resource["authorization_servers"], json!([issuer]));
    for endpoint in [
        "authorization_endpoint",
        "token_endpoint",
        "registration_endpoint",
    ] {
        assert!(
            server[endpoint].as_str().unwrap().starts_with(issuer),
            "{endpoint} must sit under the issuer"
        );
    }
}
