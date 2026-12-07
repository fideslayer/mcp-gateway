use super::gateway_origin::gateway_origin;

/// The one redirect URI the gateway registers with Auth0.
pub(super) fn gateway_callback_uri(resource_uri: &str) -> String {
    format!("{}/oauth/callback", gateway_origin(resource_uri))
}
