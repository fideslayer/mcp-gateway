use super::Authenticator;
use jsonwebtoken::jwk::JwkSet;
use std::sync::Arc;

fn authenticator() -> Authenticator {
    Authenticator {
        issuer: "https://issuer.example/".into(),
        audience: "https://mcp.example".into(),
        workspace_claim: "workspace_id".into(),
        required_scope: "fideslayer:read".into(),
        metadata_url: "https://mcp.example/.well-known/oauth-protected-resource".into(),
        keys: Arc::new(JwkSet::default()),
    }
}

#[test]
fn rejects_missing_bearer_token() {
    let error = authenticator()
        .validate(&http::HeaderMap::new())
        .unwrap_err();
    assert_eq!(error, "missing bearer token");
}

#[test]
fn rejects_unknown_key_without_network_fallback() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "authorization",
        "Bearer eyJhbGciOiJSUzI1NiJ9.e30.signature".parse().unwrap(),
    );
    let error = authenticator().validate(&headers).unwrap_err();
    assert_eq!(error, "token key id missing");
}
