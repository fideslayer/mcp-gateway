use super::allowed_origins::origin;

fn allowed(value: &str) -> String {
    origin("MCP_ALLOWED_ORIGINS", value, false).unwrap()
}

#[test]
fn derives_an_origin_from_the_resource_uri() {
    let derive = |value| origin("MCP_RESOURCE_URI", value, true).unwrap();
    assert_eq!(
        derive("https://mcp.fideslayer.com/mcp"),
        "https://mcp.fideslayer.com"
    );
    assert_eq!(
        derive("https://mcp.fideslayer.com:443/mcp"),
        "https://mcp.fideslayer.com"
    );
}

#[test]
fn normalizes_default_port_and_case_like_a_browser_origin() {
    assert_eq!(
        allowed("HTTPS://App.FidesLayer.com:443"),
        "https://app.fideslayer.com"
    );
}

#[test]
fn keeps_a_non_default_port_and_accepts_a_trailing_slash() {
    assert_eq!(allowed("http://localhost:3000/"), "http://localhost:3000");
}

#[test]
fn rejects_every_value_that_is_not_a_plain_origin() {
    for value in [
        "https://app.fideslayer.com/mcp",
        "https://app.fideslayer.com?tenant=main",
        "https://app.fideslayer.com?",
        "https://app.fideslayer.com#x",
        "https://app.fideslayer.com#",
        "https://u:p@app.fideslayer.com",
        "https://u@app.fideslayer.com",
        "app.fideslayer.com",
        "localhost:3000",
        "chrome-extension://abcdef",
    ] {
        assert!(
            origin("MCP_ALLOWED_ORIGINS", value, false).is_err(),
            "{value}"
        );
    }
}

#[test]
fn rejects_userinfo_and_opaque_origins_in_the_resource_uri_too() {
    for value in [
        "https://u:p@mcp.fideslayer.com/mcp",
        "chrome-extension://x/y",
    ] {
        assert!(origin("MCP_RESOURCE_URI", value, true).is_err(), "{value}");
    }
}
