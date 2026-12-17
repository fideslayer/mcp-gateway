use reqwest::Url;

use super::gateway_callback_uri::gateway_callback_uri;
use crate::mcp::AppState;

const PASSTHROUGH_SCOPES: &str = "openid profile email offline_access";

/// Builds the Auth0 authorize URL the browser follows after the user approves. None if the issuer URL is invalid.
pub(super) fn auth0_authorize_url(
    state: &AppState,
    client_id: &str,
    code_challenge: &str,
    gateway_state: &str,
    write_granted: bool,
) -> Option<Url> {
    let (required, write) = (&state.config.required_scope, &state.config.write_scope);
    let scope = if write_granted {
        format!("{PASSTHROUGH_SCOPES} {required} {write}")
    } else {
        format!("{PASSTHROUGH_SCOPES} {required}")
    };
    let callback = gateway_callback_uri(&state.config.resource_uri);
    let issuer = state.config.authorization_server.trim_end_matches('/');
    let mut auth0_url = Url::parse(&format!("{issuer}/authorize")).ok()?;
    auth0_url.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", callback.as_str()),
        ("state", gateway_state),
        ("code_challenge", code_challenge),
        ("code_challenge_method", "S256"),
        ("audience", state.config.resource_uri.as_str()),
        ("scope", scope.as_str()),
    ]);
    Some(auth0_url)
}
