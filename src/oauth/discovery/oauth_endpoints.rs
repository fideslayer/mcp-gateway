use super::discover_authorization_server::{DiscoveredEndpoints, discover};
use crate::mcp::AppState;

/// The authorization server URLs the gateway calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OauthEndpoints {
    pub(crate) authorize: String,
    pub(crate) token: String,
}

/// Override first, then discovery, then the Auth0 paths `{issuer}/authorize` and `{issuer}/oauth/token`.
/// Discovery is skipped when both overrides are set.
pub(crate) async fn resolve(state: &AppState) -> OauthEndpoints {
    let config = &state.config;
    let authorize_override = config.oauth_authorize_url.as_deref();
    let token_override = config.oauth_token_url.as_deref();
    let discovered = match (authorize_override, token_override) {
        (Some(_), Some(_)) => None,
        _ => discover(state).await,
    };
    combine(
        &config.authorization_server,
        authorize_override,
        token_override,
        discovered.as_ref(),
    )
}

pub(crate) fn combine(
    issuer: &str,
    authorize_override: Option<&str>,
    token_override: Option<&str>,
    discovered: Option<&DiscoveredEndpoints>,
) -> OauthEndpoints {
    let issuer = issuer.trim_end_matches('/');
    OauthEndpoints {
        authorize: authorize_override
            .map(str::to_owned)
            .or_else(|| discovered.map(|found| found.authorization_endpoint.clone()))
            .unwrap_or_else(|| format!("{issuer}/authorize")),
        token: token_override
            .map(str::to_owned)
            .or_else(|| discovered.map(|found| found.token_endpoint.clone()))
            .unwrap_or_else(|| format!("{issuer}/oauth/token")),
    }
}
