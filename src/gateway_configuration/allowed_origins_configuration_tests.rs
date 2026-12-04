use super::allowed_origins;

#[test]
fn configured_origins_trim_blanks_and_deduplicate_the_resource_origin() {
    let origins = allowed_origins::from_configured_values(
        "https://mcp.fideslayer.com/mcp",
        Some(" https://app.fideslayer.com, , https://mcp.fideslayer.com, https://app.fideslayer.com "),
    )
    .unwrap();

    assert_eq!(
        origins,
        ["https://mcp.fideslayer.com", "https://app.fideslayer.com"]
    );
}

#[test]
fn rejects_an_origin_configuration_with_a_fragment() {
    let result = allowed_origins::from_configured_values(
        "https://mcp.fideslayer.com/mcp",
        Some("https://app.fideslayer.com#callback"),
    );

    assert!(result.is_err());
}
