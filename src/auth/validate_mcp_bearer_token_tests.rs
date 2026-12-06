use super::{
    McpBearerTokenValidator,
    authentication_service_verification_response::AuthenticationServiceVerificationResponse,
};

#[tokio::test]
async fn verify_post_declares_zero_content_length_for_the_edge() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let fake_edge = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(socket.read_u8().await.unwrap());
        }
        socket
            .write_all(
                b"HTTP/1.1 401 Unauthorized\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        String::from_utf8(head).unwrap().to_ascii_lowercase()
    });
    let validator = McpBearerTokenValidator {
        auth_service_url: format!("http://{address}"),
        auth_service_api_key: "test-service-key".into(),
        required_scope: "fideslayer:read".into(),
        metadata_url: "https://mcp.example/.well-known".into(),
        client: crate::trusted_http_client::build().unwrap(),
    };
    let mut headers = http::HeaderMap::new();
    headers.insert("authorization", "Bearer test-token".parse().unwrap());

    let result = validator.validate_mcp_bearer_token(&headers).await;

    assert!(result.is_err());
    let head = fake_edge.await.unwrap();
    assert!(head.starts_with("post /v1/verify "), "{head}");
    assert!(head.contains("\r\ncontent-length: 0\r\n"), "{head}");
}

fn verified_authentication_service_response() -> AuthenticationServiceVerificationResponse {
    AuthenticationServiceVerificationResponse {
        user_id: "auth0|ofek".into(),
        workspace_ids: vec!["workspace-main".into()],
        scopes: vec!["fideslayer:read".into()],
        _requested_capabilities: vec![],
        effective_capabilities: vec![],
        _can_request_write: false,
    }
}

#[test]
fn creates_authenticated_mcp_principal_for_requested_workspace() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "workspace-main".parse().unwrap(),
    );

    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .expect("verified workspace member");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id.as_deref(), Some("workspace-main"));
}

#[test]
fn creates_workspace_discovery_principal_without_a_workspace_header() {
    let principal = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &http::HeaderMap::new(),
        "fideslayer:read",
    )
    .expect("authenticated discovery request");

    assert_eq!(principal.subject, "auth0|ofek");
    assert_eq!(principal.workspace_id, None);
    assert_eq!(principal.workspace_ids, ["workspace-main"]);
}

#[test]
fn rejects_workspace_not_granted_by_authentication_service() {
    let mut headers = http::HeaderMap::new();
    headers.insert(
        "x-fideslayer-workspace-id",
        "other-workspace".parse().unwrap(),
    );

    let error = McpBearerTokenValidator::authenticated_principal_from_verification_response(
        verified_authentication_service_response(),
        &headers,
        "fideslayer:read",
    )
    .unwrap_err();

    assert_eq!(error, "workspace access denied");
}
