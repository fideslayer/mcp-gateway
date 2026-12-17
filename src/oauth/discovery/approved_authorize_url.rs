use reqwest::Url;

use super::oauth_endpoints::resolve;
use crate::mcp::AppState;
use crate::oauth::gateway_callback_uri::gateway_callback_uri;

const PASSTHROUGH_SCOPES: &str = "openid profile email offline_access";

/// Authorization-server URL for an approved request. Sends `audience` only when enabled.
pub(in crate::oauth) async fn approved_authorize_url(
    state: &AppState,
    client_id: &str,
    gateway_state: &str,
    code_challenge: &str,
    write_granted: bool,
) -> Option<Url> {
    let (required, write) = (&state.config.required_scope, &state.config.write_scope);
    let scope = if write_granted {
        format!("{PASSTHROUGH_SCOPES} {required} {write}")
    } else {
        format!("{PASSTHROUGH_SCOPES} {required}")
    };
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let endpoints = resolve(state).await;
    let mut url = Url::parse(&endpoints.authorize).ok()?;
    let audience = state
        .config
        .oauth_send_audience
        .then_some(state.config.resource_uri.as_str());
    let mut params = vec![
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", callback.as_str()),
        ("state", gateway_state),
        ("code_challenge", code_challenge),
        ("code_challenge_method", "S256"),
    ];
    params.extend(audience.map(|value| ("audience", value)));
    params.push(("scope", scope.as_str()));
    url.query_pairs_mut().extend_pairs(params);
    Some(url)
}
