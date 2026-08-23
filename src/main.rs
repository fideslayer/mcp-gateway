mod auth;
mod gateway_configuration;
mod gateway_observability;
mod mcp;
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
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::info;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _observability =
        gateway_observability::initialize_gateway_observability("fideslayer-mcp-gateway")?;
    let config = GatewayConfiguration::load_from_environment()?;
    let bind = config.bind;
    let resource_authority = config
        .resource_uri
        .parse::<http::Uri>()
        .ok()
        .and_then(|uri| uri.authority().map(ToOwned::to_owned));
    let mut allowed_hosts = vec![
        "localhost".to_owned(),
        "127.0.0.1".to_owned(),
        "::1".to_owned(),
        "mcp-gateway".to_owned(),
        "mcp-gateway:8080".to_owned(),
    ];
    if let Some(authority) = resource_authority {
        allowed_hosts.push(authority.to_string());
    }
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
    let allowed_origins = state.config.allowed_origins.clone();
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        NeverSessionManager::default().into(),
        StreamableHttpServerConfig::default()
            .with_allowed_hosts(allowed_hosts)
            .with_allowed_origins(allowed_origins)
            .with_legacy_session_mode(false)
            .with_stateless_protocol_metadata_required(true),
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
