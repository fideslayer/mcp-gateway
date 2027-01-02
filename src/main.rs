mod auth;
mod auth_service_outage;
mod brand_icon;
mod error_reply;
mod gateway_configuration;
mod gateway_observability;
mod gateway_request_trace;
mod gateway_routes;
mod gateway_telemetry_logs;
mod mcp;
mod oauth;
mod product_analytics;
mod request_trace_code;
mod trusted_http_client;
// Registry's evidence kind, compiled from the pinned Registry: the pinned submit_run_result descriptor names `crate::modules::api::service::EvidenceKind`.
#[rustfmt::skip]
#[path = "../openapi/contracts/registry/src/modules/api/routes/runs/run_evidence/runs.evidence_kind.rs"]
#[allow(dead_code)]
mod evidence_kind;
pub mod modules {
    pub mod api {
        pub mod service {
            pub use crate::evidence_kind::EvidenceKind;
        }
    }
}
use auth::{McpBearerTokenValidator, authenticate_mcp_request};
use axum::middleware;
use gateway_configuration::GatewayConfiguration;
use gateway_routes::gateway_routes;
use mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog, mcp_routes};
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
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config,
        client,
        catalog,
    });
    let allowed_origins = state.config.allowed_origins.clone();
    let app = gateway_routes()
        .merge(mcp_routes(state.clone(), allowed_hosts, allowed_origins))
        .with_state(state.clone());
    let app = match auth {
        Some(auth) => app.layer(middleware::from_fn_with_state(
            auth,
            authenticate_mcp_request,
        )),
        None => app,
    };
    let app = error_reply::explain_refusals(app);
    let app = gateway_request_trace::trace_gateway_requests(app);
    let listener = TcpListener::bind(bind).await?;
    info!(%bind, "FidesLayer MCP gateway listening");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod main_tests;

#[cfg(test)]
#[path = "gateway_request_guard_tests.rs"]
mod gateway_request_guard_tests;
