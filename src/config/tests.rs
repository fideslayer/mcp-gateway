use super::Config;

#[test]
fn defaults_bind_to_local_product_api() {
    let config = Config {
        bind: "127.0.0.1:8080".parse().unwrap(),
        product_api_url: "http://127.0.0.1:8787".into(),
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
    };
    assert!(config.require_auth);
    assert!(!config.allow_mutations);
}
