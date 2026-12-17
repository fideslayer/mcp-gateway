mod auth;
mod gateway_configuration;
mod gateway_observability;
mod gateway_request_trace;
mod gateway_telemetry_logs;
mod mcp;
mod oauth;
mod product_analytics;
mod trusted_http_client;
use auth::{McpBearerTokenValidator, authenticate_mcp_request};
use axum::{Router, middleware, routing::get};
use gateway_configuration::GatewayConfiguration;
use mcp::{
    AppState, McpGateway, available_mcp_tool_catalog::AvailableMcpToolCatalog, health,
    protected_resource_metadata, streamable_http_config,
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    mcp::tool_contract::export_and_exit_if_requested()?;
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
    let client = trusted_http_client::build()?;
    let catalog = AvailableMcpToolCatalog::load_from_generated_catalog(&config.service_base_urls)?;
    let auth = config.require_auth.then(|| {
        Arc::new(McpBearerTokenValidator::from_config(
            &config,
            client.clone(),
        ))
    });
    let state = Arc::new(AppState {
        oauth_pending: Default::default(),
        config,
        client,
        catalog,
    });
    let allowed_origins = state.config.allowed_origins.clone();
    let mcp_state = state.clone();
    let mcp_service = StreamableHttpService::new(
        move || Ok(McpGateway::new(mcp_state.clone())),
        NeverSessionManager::default().into(),
        streamable_http_config(allowed_hosts, allowed_origins),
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
    let app = gateway_request_trace::trace_gateway_requests(app);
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
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource_metadata),
        )
        .route(
            "/mcp/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .merge(oauth::oauth_routes())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod main_tests;
