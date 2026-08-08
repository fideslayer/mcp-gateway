mod auth;
mod config;
mod mcp;
mod telemetry;

use std::sync::Arc;

use auth::{Authenticator, middleware as authenticate};
use axum::{Router, middleware, routing::get};
use config::Config;
use mcp::{AppState, McpGateway, catalog::ToolCatalog, health, protected_resource_metadata};
use reqwest::Client;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _telemetry = telemetry::init("fideslayer-mcp-gateway")?;
    let config = Config::from_env()?;
    let bind = config.bind;
    let client = Client::new();
    let catalog = ToolCatalog::load(&client, &config.openapi_services).await?;
    let auth = if config.require_auth {
        Some(Arc::new(
            Authenticator::from_config(&config, &client).await?,
        ))
    } else {
        None
    };
    let state = Arc::new(AppState {
        config,
        client,
        catalog,
    });
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default(),
    );
    let app = Router::new()
        .route("/health", get(health))
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .nest_service("/mcp", mcp_service)
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());
    let app = match auth {
        Some(auth) => app.layer(middleware::from_fn_with_state(auth, authenticate)),
        None => app,
    };
    let listener = TcpListener::bind(bind).await?;
    info!(%bind, "FidesLayer MCP gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}
