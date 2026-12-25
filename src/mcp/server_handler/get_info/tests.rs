use super::get_info;

#[test]
fn advertises_tools_capability() {
    let info = serde_json::to_value(get_info()).expect("serialize server info");

    assert!(info["capabilities"]["tools"].is_object());
}

#[test]
fn instructions_tell_the_agent_to_create_flows() {
    let instructions = get_info().instructions.expect("instructions are set");

    assert!(instructions.contains("You can create flows"));
    assert!(instructions.contains("registry__list_flows"));
    assert!(instructions.contains("registry__create_flow_after_discovery"));
    assert!(instructions.contains("Never record \"not applicable\""));
}

#[test]
fn advertises_the_brand_icon() {
    let info = serde_json::to_value(get_info()).expect("serialize server info");
    let icon = &info["serverInfo"]["icons"][0];

    assert_eq!(icon["mimeType"], "image/png");
    assert!(
        icon["src"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
}
