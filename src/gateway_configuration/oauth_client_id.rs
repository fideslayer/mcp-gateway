/// A blank or whitespace-only MCP_OAUTH_CLIENT_ID means the shared client is not configured.
pub(super) fn from_configured_value(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}
