/// The gateway origin: the configured resource URI without a trailing slash.
pub(crate) fn gateway_origin(resource_uri: &str) -> String {
    resource_uri.trim_end_matches('/').to_owned()
}
