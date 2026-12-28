use super::trace_json_rpc_errors::traced;

#[test]
fn an_unknown_method_with_non_object_data_still_says_what_is_wrong() {
    let reply =
        br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no/x","data":"raw"}}"#;

    let out = traced(reply, "abc").unwrap();

    let out: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(out["error"]["message"], "Method not found: no/x");
    assert_eq!(out["error"]["data"], "raw");
}

#[test]
fn the_gateway_unknown_tool_reply_keeps_its_wording() {
    let reply = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Tool not found"}}"#;

    let out = traced(reply, "abc").unwrap();

    let out: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(out["error"]["message"], "Tool not found");
    assert_eq!(out["error"]["data"]["trace_id"], "abc");
}
