use std::{collections::BTreeMap, sync::Arc};

use crate::{
    gateway_configuration::GatewayConfiguration,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog},
};

pub(crate) fn oauth_test_state(resource_uri: &str, oauth_client_id: Option<&str>) -> Arc<AppState> {
    Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        config: GatewayConfiguration {
            bind: "127.0.0.1:8080".parse().unwrap(),
            require_auth: true,
            downstream_api_key: "test-key".into(),
            downstream_context_secret: "test-secret".into(),
            auth_service_url: "http://auth-service:8788".into(),
            auth_service_api_key: "test-key".into(),
            authorization_server: "https://issuer.example/".into(),
            required_scope: "fideslayer:read".into(),
            write_scope: "fideslayer:write".into(),
            resource_uri: resource_uri.into(),
            resource_metadata_url: format!("{resource_uri}/.well-known/oauth-protected-resource"),
            allowed_origins: vec!["http://127.0.0.1:8080".into()],
            service_base_urls: BTreeMap::from([("registry".into(), "http://api:8787".into())]),
            posthog: None,
            oauth_client_id: oauth_client_id.map(str::to_owned),
            approval_page_url: Some("https://approval.example/oauth/mcp/authorize".into()),
            oauth_authorize_url: None,
            oauth_token_url: None,
            oauth_send_audience: true,
        },
        client: reqwest::Client::new(),
        catalog: AvailableMcpToolCatalog::load_from_generated_catalog(&BTreeMap::from([(
            "registry".into(),
            "http://api:8787".into(),
        )]))
        .unwrap(),
    })
}
