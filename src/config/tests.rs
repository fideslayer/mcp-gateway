use std::collections::BTreeMap;

use super::Config;

#[test]
fn config_preserves_auth_policy() {
    let config = Config {
        bind: "127.0.0.1:8080".parse().unwrap(),

        require_auth: true,
        allow_mutations: false,
        downstream_api_key: "internal-test-key".into(),
        downstream_context_secret: "context-signing-secret".into(),
        jwt_issuer: "https://issuer.example/".into(),
        jwt_audience: "https://mcp.example".into(),
        jwks_url: "https://issuer.example/.well-known/jwks.json".into(),
        workspace_claim: "workspace_id".into(),
        required_scope: "fideslayer:read".into(),
        resource_uri: "https://mcp.example".into(),
        service_base_urls: BTreeMap::new(),
    };
    assert!(config.require_auth);
    assert!(!config.allow_mutations);
}
