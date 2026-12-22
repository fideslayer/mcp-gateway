use std::future::IntoFuture;

use axum::{Router, http::StatusCode, routing::post};
use http::request::Request;

use super::authorize_tool_mutation::authorize_tool_mutation;
use crate::mcp::available_mcp_tool_catalog::available_mcp_tool_catalog_test_support::mutating_available_mcp_tool;

#[tokio::test]
async fn a_408_or_429_authorize_answer_is_an_outage_not_a_denial() {
    for status in [StatusCode::REQUEST_TIMEOUT, StatusCode::TOO_MANY_REQUESTS] {
        let app = Router::new().route("/v1/authorize", post(move || async move { status }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(axum::serve(listener, app).into_future());
        let mut config = super::call_owning_service_test_support::config();
        config.auth_service_url = format!("http://{address}");
        let parts = Request::builder()
            .header("authorization", "Bearer test-token")
            .body(())
            .unwrap()
            .into_parts()
            .0;
        let result = authorize_tool_mutation(
            &mutating_available_mcp_tool("http://registry.test".into()),
            Some("workspace_456"),
            &parts,
            &reqwest::Client::new(),
            &config,
        )
        .await;
        server.abort();
        let text = serde_json::to_string(&*result.unwrap_err()).unwrap();
        assert!(
            text.contains("Authorization service unavailable"),
            "{status}: {text}"
        );
    }
}
