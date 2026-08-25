use super::get_info;

#[test]
fn advertises_tools_capability() {
    let info = serde_json::to_value(get_info()).expect("serialize server info");

    assert!(info["capabilities"]["tools"].is_object());
}
