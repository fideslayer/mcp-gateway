mod config;
mod mcp;

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use config::Config;
use mcp::{AppState, health, mcp};
use reqwest::Client;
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
    let app = Router::new()
        .route("/health", get(health))
        .route("/mcp", post(mcp))
        .with_state(state);
    let listener = TcpListener::bind(bind).await?;
    info!(%bind, "FidesLayer MCP gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}
