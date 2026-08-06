mod config;
mod mcp;

use std::sync::Arc;

use axum::{Router, routing::get};
use config::Config;
use mcp::{AppState, McpGateway, health};
use reqwest::Client;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let config = Config::from_env()?;
    let bind = config.bind;
    let state = Arc::new(AppState {
        config,
        client: Client::new(),
    });
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default(),
    );
    let app = Router::new()
        .route("/health", get(health))
        .nest_service("/mcp", mcp_service);
    let listener = TcpListener::bind(bind).await?;
    info!(%bind, "FidesLayer MCP gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}
