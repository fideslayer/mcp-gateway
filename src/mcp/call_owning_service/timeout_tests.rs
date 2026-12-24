use std::{sync::Arc, time::Duration};

use http::request::Request;
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

use super::{
    call_owning_service_test_support::config, read_owning_service_body::read_owning_service_body,
};
use crate::auth::AuthenticatedMcpPrincipal;
use crate::mcp::{
    AppState, McpGateway,
    available_mcp_tool_catalog::{
        AvailableMcpToolCatalog,
        available_mcp_tool_catalog_test_support::{
            mutating_available_mcp_tool, read_only_available_mcp_tool,
        },
    },
};

// The clock is paused, so the limit passes at once.
#[tokio::test(start_paused = true)]
async fn a_service_that_never_answers_ends_the_call() {
    // Bound and never accepted: the connection opens and no reply comes.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let gateway = McpGateway::new(Arc::new(AppState {
        oauth_pending: Default::default(),
        oauth_discovery: Default::default(),
        oauth_discovery_failed_at: Default::default(),
        config: config(),
        client: crate::trusted_http_client::build().unwrap(),
        catalog: AvailableMcpToolCatalog::default(),
    }));
    let mut request = Request::new(());
    request.extensions_mut().insert(AuthenticatedMcpPrincipal {
        subject: "user_123".into(),
        workspace_id: Some("workspace_456".into()),
        workspace_ids: vec!["workspace_456".into()],
        scopes: vec!["fideslayer:read".into()],
        effective_capabilities: vec!["read".into()],
    });
    let parts = request.into_parts().0;
    let tool = read_only_available_mcp_tool(url);
    let call = gateway.call_owning_service(&tool, json!({"workspace_id": "workspace_456"}), &parts);
    let error = tokio::time::timeout(Duration::from_secs(600), call)
        .await
        .expect("the client has no time limit")
        .unwrap_err()
        .into_mcp_error();
    assert_eq!(
        error.message,
        "The service did not answer in time. Try again."
    );
}

#[tokio::test]
async fn a_mutation_whose_reply_body_stalls_may_already_be_done() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = [0; 1024];
        assert!(stream.read(&mut request).await.unwrap() > 0);
        let head = b"HTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\n";
        stream.write_all(head).await.unwrap();
        std::future::pending::<()>().await;
    });
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(500))
        .build()
        .unwrap();
    let response = client.post(&url).send().await.unwrap();
    let parts = Request::new(()).into_parts().0;
    let tool = mutating_available_mcp_tool(url);
    let error = read_owning_service_body(response, &tool, &parts)
        .await
        .unwrap_err()
        .into_mcp_error();
    assert!(
        error.message.contains("may already be done"),
        "{}",
        error.message
    );
    server.abort();
}
