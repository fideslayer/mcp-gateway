use super::*;
use crate::auth::log_buffer_test_support::LogBuffer;
use serde_json::json;

#[test]
fn wraps_only_mcp_flow_lists_with_discovery_metadata() {
    let mut headers = HeaderMap::new();
    headers.insert(DISCOVERY_TOKEN_HEADER, "token".parse().expect("header"));
    headers.insert(DISCOVERY_EXPIRES_HEADER, "123".parse().expect("header"));
    let wrapped = create_discovery_catalog_result(
        "registry__list_flows",
        &headers,
        json!([{ "name": "checkout" }]),
        None,
    );
    assert_eq!(wrapped["capability_token"], "token");
    assert_eq!(wrapped["expires_at"], 123);
    let unchanged = create_discovery_catalog_result(
        "registry__get_flow",
        &headers,
        json!({ "id": "flow-1" }),
        None,
    );
    assert_eq!(unchanged["id"], "flow-1");
}

#[test]
fn logs_a_dropped_discovery_token_without_its_value() {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let mut unreadable = HeaderMap::new();
    let value = HeaderValue::from_bytes(b"secret\xff").expect("header");
    unreadable.insert(DISCOVERY_TOKEN_HEADER, value);
    for (headers, reason) in [(HeaderMap::new(), "missing"), (unreadable, "unreadable")] {
        let body =
            create_discovery_catalog_result("registry__list_flows", &headers, json!([]), None);
        assert_eq!(body, json!([]));
        let logs = logs.contents();
        assert!(logs.contains(&format!("reason=\"{reason}\"")), "{logs}");
    }
    let logs = logs.contents();
    assert!(logs.contains("tool=registry__list_flows"), "{logs}");
    assert!(!logs.contains("secret"), "{logs}");
    assert!(!logs.contains("trace_code"), "{logs}");
}
