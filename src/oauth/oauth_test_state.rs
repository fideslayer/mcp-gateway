use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

use super::discovery::discover_authorization_server::DiscoveredEndpoints;
use crate::{
    gateway_configuration::GatewayConfiguration,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog},
};

pub(crate) fn oauth_test_state(resource_uri: &str, oauth_client_id: Option<&str>) -> Arc<AppState> {
    Arc::new(AppState {
        oauth_pending: Default::default(),
        config: GatewayConfiguration {
            bind: "127.0.0.1:8080".parse().unwrap(),
            require_auth: true,
            downstream_api_key: "test-key".into(),
            downstream_context_secret: "test-secret".into(),
            auth_service_url: "http://auth-service:8788".into(),
            auth_service_api_key: "test-key".into(),
            authorization_server: "https://issuer.example/".into(),
            authorization_server_internal_url: None,
            required_scope: "fideslayer:read".into(),
            write_scope: "fideslayer:write".into(),
            resource_uri: resource_uri.into(),
            resource_metadata_url: format!("{resource_uri}/.well-known/oauth-protected-resource"),
            allowed_origins: vec!["http://127.0.0.1:8080".into()],
            service_base_urls: BTreeMap::from([("registry".into(), "http://api:8787".into())]),
            posthog: None,
            oauth_client_id: oauth_client_id.map(str::to_owned),
            approval_page_url: Some("https://approval.example/oauth/mcp/authorize".into()),
            allow_insecure_authorization_server: false,
            oauth_authorize_url: None,
            oauth_token_url: None,
            oauth_revocation_url: None,
            oauth_send_audience: true,
        },
        // Preset so issuer.example is never contacted. Equals the Auth0 paths.
        oauth_discovery: OnceLock::from(DiscoveredEndpoints {
            authorization_endpoint: "https://issuer.example/authorize".into(),
            token_endpoint: "https://issuer.example/oauth/token".into(),
            revocation_endpoint: None,
        }),
        oauth_discovery_failed_at: Default::default(),
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
            "registry".into(),
            "http://api:8787".into(),
        )]))
        .unwrap(),
    })
}

/// Points the state at another issuer and drops the cached discovery for issuer.example.
pub(crate) fn use_issuer(state: &mut Arc<AppState>, issuer: impl Into<String>) {
    let state = Arc::make_mut(state);
    state.config.authorization_server = issuer.into();
    state.oauth_discovery = Default::default();
}
