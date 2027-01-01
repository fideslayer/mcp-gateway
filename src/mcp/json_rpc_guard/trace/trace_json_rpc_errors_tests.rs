use super::trace_json_rpc_errors::{read_failure_reply, traced};

#[test]
fn an_unknown_method_with_a_space_says_what_is_wrong() {
    let reply = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no x"}}"#;

    let out: serde_json::Value = serde_json::from_slice(&traced(reply, "abc").unwrap()).unwrap();
    assert_eq!(out["error"]["message"], "Method not found: no x");
    assert_eq!(out["error"]["data"]["trace_id"], "abc");
}

#[test]
fn a_known_unsupported_method_says_what_is_wrong() {
    let reply = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"prompts/list"}}"#;

    let out: serde_json::Value = serde_json::from_slice(&traced(reply, "abc").unwrap()).unwrap();
    assert_eq!(out["error"]["message"], "Method not found: prompts/list");
}

#[test]
fn a_read_failure_reply_is_an_internal_error_with_the_trace_id() {
    let out: serde_json::Value = serde_json::from_slice(&read_failure_reply("abc")).unwrap();
    assert_eq!(out["error"]["code"], -32603);
    assert_eq!(out["error"]["data"]["trace_id"], "abc");
}

#[test]
fn an_unknown_method_with_non_object_data_still_says_what_is_wrong() {
    let reply =
        br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no/x","data":"raw"}}"#;

    let out = traced(reply, "abc").unwrap();

    let out: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(out["error"]["message"], "Method not found: no/x");
    assert_eq!(out["error"]["data"]["value"], "raw");
    assert_eq!(out["error"]["data"]["trace_id"], "abc");
}

#[test]
fn the_gateway_unknown_tool_reply_keeps_its_wording() {
    let reply = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Tool not found"}}"#;

    let out = traced(reply, "abc").unwrap();

    let out: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(out["error"]["message"], "Tool not found");
    assert_eq!(out["error"]["data"]["trace_id"], "abc");
}
