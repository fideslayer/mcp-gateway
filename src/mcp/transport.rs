use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;

use super::json_rpc_guard::MAX_REQUEST_BODY_BYTES;

/// Existing authenticated clients negotiate the protocol during initialization.
fn stateless_protocol_metadata_is_required() -> bool {
    false
}

/// Builds a stateless transport configuration compatible with initialized clients.
pub(crate) fn streamable_http_config(
    allowed_hosts: Vec<String>,
    allowed_origins: Vec<String>,
) -> StreamableHttpServerConfig {
    StreamableHttpServerConfig::default()
        .with_allowed_hosts(allowed_hosts)
        .with_allowed_origins(allowed_origins)
        .with_legacy_session_mode(false)
        .with_stateless_protocol_metadata_required(stateless_protocol_metadata_is_required())
        .with_max_request_body_bytes(MAX_REQUEST_BODY_BYTES)
}

#[cfg(test)]
mod tests {
    use crate::mcp::json_rpc_guard::MAX_REQUEST_BODY_BYTES;

    #[test]
    fn accepts_authenticated_follow_up_requests_without_stateless_protocol_metadata() {
        assert!(!super::stateless_protocol_metadata_is_required());
    }

    #[test]
    fn rmcp_reads_the_same_request_body_limit_as_the_guard() {
        let config = super::streamable_http_config(vec![], vec![]);

        assert_eq!(config.max_request_body_bytes, MAX_REQUEST_BODY_BYTES);
    }
}
