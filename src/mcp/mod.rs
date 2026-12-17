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
mod list_available_mcp_tools;
mod reject_malformed_json_rpc;
mod select_available_mcp_tool;
#[path = "server_handler/server_handler.rs"]
mod server_handler;
#[cfg(test)]
mod streamable_http_compliance_tests;
mod transport;

use std::sync::Arc;

use axum::{Router, middleware::from_fn};
use reject_malformed_json_rpc::reject_malformed_json_rpc;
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
        .layer(from_fn(reject_malformed_json_rpc))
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
