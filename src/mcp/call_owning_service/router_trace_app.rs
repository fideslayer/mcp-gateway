use std::{collections::BTreeMap, sync::Arc};

use axum::{
    Router,
    extract::Request,
    middleware::{self, Next},
};

use super::call_owning_service_test_support;
use crate::{
    auth::AuthenticatedMcpPrincipal,
    mcp::{AppState, available_mcp_tool_catalog::AvailableMcpToolCatalog, mcp_routes},
};

/// The production router, with `url` as Auth Service and registry and a writing principal.
pub(super) fn router_with_writer(url: String) -> Router {
    let mut config = call_owning_service_test_support::config();
    config.auth_service_url = url.clone();
    config.service_base_urls = BTreeMap::from([("registry".into(), url)]);
    let catalog =
        AvailableMcpToolCatalog::load_from_generated_catalog(&config.service_base_urls).unwrap();
    let state = Arc::new(AppState {
        config,
        client: reqwest::Client::new(),
        catalog,
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
    });
    let principal = AuthenticatedMcpPrincipal {
        subject: "trace-test-user".into(),
        workspace_id: None,
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into(), "fideslayer:write".into()],
        effective_capabilities: vec!["write".into()],
    };
    crate::gateway_routes()
        .merge(mcp_routes(state.clone(), vec!["localhost".into()], vec![]))
        .with_state(state)
        .layer(middleware::from_fn(move |mut req: Request, next: Next| {
            req.extensions_mut().insert(principal.clone());
            async move { next.run(req).await }
        }))
}
