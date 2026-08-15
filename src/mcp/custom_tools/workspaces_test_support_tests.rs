use std::future::IntoFuture;

use axum::Router;
use http::request::{Parts, Request};

use crate::{
    auth::AuthenticatedMcpPrincipal,
    gateway_configuration::GatewayConfiguration,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog},
};

/// Serves the given Auth Service routes and returns application state pointed at them.
pub(super) async fn state_for(auth_service: Router) -> AppState {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, auth_service).into_future());
    AppState {
        config: config(format!("http://{address}")),
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::default(),
    }
}

/// Builds request parts carrying a bearer token and the given principal.
pub(super) fn parts_for(principal: AuthenticatedMcpPrincipal) -> Parts {
    let mut request = Request::new(());
    request
        .headers_mut()
        .insert("authorization", "Bearer caller-token".parse().unwrap());
    request.extensions_mut().insert(principal);
    request.into_parts().0
}

/// A principal holding read scope only.
pub(super) fn reader() -> AuthenticatedMcpPrincipal {
    AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: Some("workspace_456".into()),
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec![],
    }
}

/// A principal holding write scope and an effective write capability.
pub(super) fn writer() -> AuthenticatedMcpPrincipal {
    AuthenticatedMcpPrincipal {
        scopes: vec!["fideslayer:read".into(), "fideslayer:write".into()],
        effective_capabilities: vec!["write".into()],
        ..reader()
    }
}

/// Reads the text payload out of a tool call result.
pub(super) fn result_text(result: &rmcp::model::CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|block| block.as_text().map(|text| text.text.clone()))
        .collect()
}

fn config(auth_service_url: String) -> GatewayConfiguration {
    GatewayConfiguration {
        bind: "127.0.0.1:8080".parse().unwrap(),
        require_auth: true,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        auth_service_url,
        auth_service_api_key: "auth-service-key".into(),
        authorization_server: "https://issuer.example/".into(),
        required_scope: "fideslayer:read".into(),
        write_scope: "fideslayer:write".into(),
        resource_uri: "https://mcp.example".into(),
        resource_metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        service_base_urls: std::collections::BTreeMap::new(),
    }
}
