use axum::http::{StatusCode, header::WWW_AUTHENTICATE};

use super::oauth_discovery_test_support::{
    ORIGIN_METADATA_URL, UNREACHABLE_AUTH_SERVICE, fetch, gateway_app, post_mcp,
    rejecting_auth_service_url,
};

#[tokio::test]
async fn missing_bearer_returns_401_with_resource_metadata_challenge() {
    let response = post_mcp(gateway_app(UNREACHABLE_AUTH_SERVICE), "/mcp", None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[WWW_AUTHENTICATE].to_str().unwrap(),
        format!("Bearer resource_metadata=\"{ORIGIN_METADATA_URL}\"")
    );
}

#[tokio::test]
async fn invalid_bearer_returns_401_with_resource_metadata_challenge() {
    let auth_url = rejecting_auth_service_url().await;
    let response = post_mcp(gateway_app(&auth_url), "/mcp", Some("not-a-real-token")).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers()[WWW_AUTHENTICATE].to_str().unwrap(),
        format!("Bearer resource_metadata=\"{ORIGIN_METADATA_URL}\"")
    );
}

#[tokio::test]
async fn no_mcp_path_reaches_tools_without_a_bearer_token() {
    for path in [
        "/mcp",
        "/mcp/",
        "/mcp/anything",
        "/mcp/.well-known/x",
        "/mcp/.well-known/../x",
        "/mcp/.well-known/oauth-protected-resource/",
        "/mcp/.well-known/oauth-protected-resource",
    ] {
        let response = post_mcp(gateway_app(UNREACHABLE_AUTH_SERVICE), path, None).await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "path {path}");
    }
    let metadata = fetch(
        gateway_app(UNREACHABLE_AUTH_SERVICE),
        "/mcp/.well-known/oauth-protected-resource",
    )
    .await;
    assert_eq!(metadata.status(), StatusCode::OK);
}
