mod support;

use std::{
    collections::BTreeMap,
    future::IntoFuture,
    sync::{Arc, Mutex},
};

use axum::{Router, routing::get};
use http::request::Request;
use serde_json::json;

use crate::{
    auth::Principal,
    mcp::{AppState, McpGateway, catalog::ToolCatalog},
};
use support::{capture, config};

#[tokio::test]
async fn proxy_forwards_only_signed_downstream_context() {
    let captured = Arc::new(Mutex::new(None));
    let app = Router::new()
        .route("/items", get(capture))
        .with_state(Arc::clone(&captured));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, app).into_future());
    let url = format!("http://{address}");
    let tool = ToolCatalog::from_generated(&BTreeMap::from([
        ("billing".into(), "http://billing.invalid".into()),
        ("product".into(), url),
    ]))
    .unwrap()
    .get("product__list", false)
    .unwrap()
    .clone();
    let gateway = McpGateway::new(Arc::new(AppState {
        config: config(),
        client: reqwest::Client::new(),
        catalog: ToolCatalog::default(),
    }));
    let mut request = Request::new(());
    request.extensions_mut().insert(Principal {
        subject: "user_123".into(),
        workspace_id: "workspace_456".into(),
        scopes: vec!["fideslayer:read".into()],
    });
    gateway
        .proxy(&tool, json!({}), &request.into_parts().0)
        .await
        .unwrap();
    let headers = captured.lock().unwrap().take().unwrap();
    assert_eq!(headers["x-fideslayer-context-version"], "v1");
    assert_eq!(headers["x-fideslayer-context-sub"], "user_123");
    assert_eq!(
        headers["x-fideslayer-context-workspace-id"],
        "workspace_456"
    );
    assert!(headers.contains_key("x-fideslayer-context-signature"));
    assert!(!headers.contains_key("authorization"));
}
