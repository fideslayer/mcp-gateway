//! One real rmcp or axum reply for each row of the refusal layer's cause table,
//! so a reworded or unreachable library text fails here.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderValue, Request, header},
};
use tower::ServiceExt;

use crate::{
    error_reply::explain_refusals, gateway_routes::gateway_routes, main_tests::test_state,
    mcp::mcp_routes,
};

/// Sends a good ping with `name` replaced by each of `values`, and returns the error.
async fn cause_of(uri: &str, name: &str, values: &[&[u8]]) -> String {
    let state = test_state();
    let origins = vec!["https://app.example".to_owned()];
    let app: Router = gateway_routes()
        .merge(mcp_routes(state.clone(), vec!["localhost".into()], origins))
        .with_state(state);
    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let mut request = Request::builder()
        .method(if uri == "/mcp" { "POST" } else { "GET" })
        .uri(uri)
        .header(header::HOST, "localhost")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(ping))
        .unwrap();
    let name = header::HeaderName::from_bytes(name.as_bytes()).unwrap();
    request.headers_mut().remove(&name);
    for value in values {
        let value = HeaderValue::from_bytes(value).unwrap();
        request.headers_mut().append(&name, value);
    }
    let response = explain_refusals(app).oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    body["error"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn each_library_refusal_keeps_its_cause() {
    let version = "mcp-protocol-version";
    let cases: [(&str, &str, &[&[u8]], &str); 10] = [
        ("/mcp", version, &[b"1999-01-01"], "does not support"),
        ("/mcp", version, &[b"\xff"], "is not readable"),
        ("/mcp", "host", &[b"a b"], "Host header is not valid"),
        ("/mcp", "host", &[], "Host header is missing"),
        ("/mcp", "host", &[b"evil.example"], "for this host"),
        ("/mcp", "origin", &[b"not a url"], "from this origin"),
        (
            "/mcp",
            "origin",
            &[b"https://evil.example"],
            "from this origin",
        ),
        ("/mcp", "mcp-session-id", &[b"a", b"b"], "sent twice"),
        (
            "/mcp",
            "content-type",
            &[b"text/plain"],
            "to application/json",
        ),
        (
            "/oauth/callback?code=a&code=b",
            "host",
            &[b"localhost"],
            "address query",
        ),
    ];
    for (uri, name, values, words) in cases {
        let error = cause_of(uri, name, values).await;

        assert!(error.contains(words), "{uri} {name}: {error}");
    }
}
