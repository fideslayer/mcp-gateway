mod authorize_mutation;
pub mod available_mcp_tool_catalog;
mod call_owning_service;
mod can_principal_write;
mod create_mcp_tool_call_result;
mod custom_tools;
mod handle_mcp_tool_call;
pub(crate) mod tool_contract;

#[cfg(test)]
mod authorize_mutation_tests;
mod json_rpc_guard;
mod list_available_mcp_tools;
mod select_available_mcp_tool;
#[path = "server_handler/server_handler.rs"]
mod server_handler;
#[cfg(test)]
mod streamable_http_compliance;
mod transport;

use std::sync::Arc;

use axum::{Router, middleware::from_fn};
use json_rpc_guard::{reject_malformed_json_rpc, trace_json_rpc_errors};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};

pub use handle_mcp_tool_call::McpGateway;
pub(crate) use transport::streamable_http_config;

#[derive(Clone)]
pub struct AppState {
    pub config: crate::gateway_configuration::GatewayConfiguration,
    pub client: reqwest::Client,
    pub catalog: available_mcp_tool_catalog::AvailableMcpToolCatalog,
    pub oauth_pending: crate::oauth::PendingAuthorizationStore,
    /// Successful OpenID discovery result, cached for the process lifetime.
    pub oauth_discovery: std::sync::OnceLock<crate::oauth::DiscoveredEndpoints>,
    /// When the last discovery attempt failed. A failure is not retried for a short time.
    pub oauth_discovery_failed_at: std::sync::Arc<tokio::sync::Mutex<Option<std::time::Instant>>>,
}

/// Serves the MCP Streamable HTTP endpoint at `/mcp`. Used by the binary and by tests.
pub(crate) fn mcp_routes<S>(
    state: Arc<AppState>,
    allowed_hosts: Vec<String>,
    allowed_origins: Vec<String>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let service = StreamableHttpService::new(
        move || Ok(McpGateway::new(state.clone())),
        NeverSessionManager::default().into(),
        streamable_http_config(allowed_hosts, allowed_origins),
    );
    Router::new()
        .nest_service("/mcp", service)
        // `route_layer`, not `layer`: an unknown address answers 404, not a JSON-RPC error.
        .route_layer(from_fn(reject_malformed_json_rpc))
        .route_layer(from_fn(trace_json_rpc_errors))
}

use axum::{Json, extract::State, response::IntoResponse};
use serde_json::json;

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": "fideslayer-mcp-gateway" }))
}

pub async fn protected_resource_metadata(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(json!({
        "resource": state.config.resource_uri,
        "authorization_servers": [match state.config.oauth_client_id {
            Some(_) => crate::oauth::gateway_origin(&state.config.resource_uri),
            None => state.config.authorization_server.clone(),
        }],
        "scopes_supported": [
            state.config.required_scope,
            state.config.write_scope,
        ],
    }))
}

#[cfg(test)]
#[path = "protected_resource_metadata_tests.rs"]
mod protected_resource_metadata_tests;
