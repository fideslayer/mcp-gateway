mod auth;
mod gateway_configuration;
mod gateway_observability;
mod mcp;

use std::sync::Arc;

use auth::{McpBearerTokenValidator, authenticate_mcp_request};
use axum::{Router, middleware, routing::get};
use gateway_configuration::GatewayConfiguration;
use mcp::{
    AppState, McpGateway, available_mcp_tool_catalog::AvailableMcpToolCatalog, health,
    protected_resource_metadata,
};
use reqwest::Client;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _observability =
        gateway_observability::initialize_gateway_observability("fideslayer-mcp-gateway")?;
    let config = GatewayConfiguration::load_from_environment()?;
    let bind = config.bind;
    let client = Client::new();
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&config.service_base_urls)?;
    let auth = config.require_auth.then(|| {
        Arc::new(McpBearerTokenValidator::from_config(
            &config,
            client.clone(),
        ))
    });
    let state = Arc::new(AppState {
        config,
        client,
        catalog,
    });
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        NeverSessionManager::default().into(),
        StreamableHttpServerConfig::default().with_legacy_session_mode(false),
    );
    let app = gateway_routes()
        .nest_service("/mcp", mcp_service)
        .with_state(state.clone());
    let app = match auth {
        Some(auth) => app.layer(middleware::from_fn_with_state(
            auth,
            authenticate_mcp_request,
        )),
        None => app,
    };
    let app = app.layer(
        TraceLayer::new_for_http()
            .make_span_with(gateway_observability::create_gateway_request_trace_span),
    );
    let listener = TcpListener::bind(bind).await?;
    info!(%bind, "FidesLayer MCP gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}

fn gateway_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .route(
            "/mcp/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod main_tests;
