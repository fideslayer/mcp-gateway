use serde_json::json;

use super::oauth_discovery_test_support::{
    RESOURCE, UNREACHABLE_AUTH_SERVICE, fetch, gateway_app, json_body,
};

#[tokio::test]
async fn challenge_url_and_suffix_url_serve_the_same_protected_resource_metadata() {
    let app = gateway_app(UNREACHABLE_AUTH_SERVICE);
    let challenged = fetch(app.clone(), "/.well-known/oauth-protected-resource").await;
    assert_eq!(challenged.status(), axum::http::StatusCode::OK);
    let root = json_body(challenged).await;
    let suffix = json_body(fetch(app, "/.well-known/oauth-protected-resource/mcp").await).await;

    assert_eq!(suffix, root);
    assert_eq!(
        root,
        json!({
            "resource": RESOURCE,
            "authorization_servers": ["https://mcp.example/mcp"],
            "scopes_supported": ["fideslayer:read", "fideslayer:write"],
        })
    );
}

#[tokio::test]
async fn protected_resource_metadata_matches_authorization_server_metadata() {
    let app = gateway_app(UNREACHABLE_AUTH_SERVICE);
    let resource =
        json_body(fetch(app.clone(), "/.well-known/oauth-protected-resource").await).await;
    let server = json_body(fetch(app, "/.well-known/oauth-authorization-server").await).await;

    let issuer = server["issuer"].as_str().unwrap();
    assert_eq!(resource["authorization_servers"], json!([issuer]));
    for endpoint in [
        "authorization_endpoint",
        "token_endpoint",
        "registration_endpoint",
    ] {
        assert!(
            server[endpoint].as_str().unwrap().starts_with(issuer),
            "{endpoint} must sit under the issuer"
        );
    }
}
