use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{
        Request, Response, StatusCode,
        header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    },
    middleware,
    routing::post,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use tower::ServiceExt;

use super::oauth_test_state::oauth_test_state;
use crate::{
    auth::{McpBearerTokenValidator, authenticate_mcp_request},
    mcp::{AppState, McpGateway, streamable_http_config},
};

pub(super) const RESOURCE: &str = "https://mcp.example/mcp";
pub(super) const ORIGIN_METADATA_URL: &str =
    "https://mcp.example/.well-known/oauth-protected-resource";
pub(super) const UNREACHABLE_AUTH_SERVICE: &str = "http://127.0.0.1:1";
pub(super) const TOOLS_LIST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;

/// Mirrors the production composition in `main`: routes, then the MCP service, then auth.
pub(super) fn gateway_app(auth_service_url: &str) -> Router {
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
    crate::gateway_routes::gateway_routes()
        .nest_service("/mcp", mcp_service)
        .with_state(state)
        .layer(middleware::from_fn_with_state(
            validator,
            authenticate_mcp_request,
        ))
}

pub(super) async fn rejecting_auth_service_url() -> String {
    let app = Router::new().route("/v1/verify", post(|| async { StatusCode::UNAUTHORIZED }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

pub(super) async fn post_mcp(app: Router, path: &str, bearer: Option<&str>) -> Response<Body> {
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

pub(super) async fn fetch(app: Router, path: &str) -> Response<Body> {
    app.oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

pub(super) async fn json_body(response: Response<Body>) -> serde_json::Value {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}
