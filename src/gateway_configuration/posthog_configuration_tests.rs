use super::PostHogConfiguration;

#[test]
fn blank_or_missing_token_disables_product_events() {
    assert!(PostHogConfiguration::from_values(None, None).is_none());
    assert!(PostHogConfiguration::from_values(Some("  ".into()), None).is_none());
}

#[test]
fn host_defaults_to_eu_cloud_and_drops_trailing_slash() {
    let defaulted = PostHogConfiguration::from_values(Some("phc_test".into()), None).unwrap();
    assert_eq!(defaulted.host, "https://eu.i.posthog.com");

    let custom = PostHogConfiguration::from_values(
        Some(" phc_test ".into()),
        Some("https://ph.example/".into()),
    )
    .unwrap();
    assert_eq!(custom.project_token, "phc_test");
    assert_eq!(custom.host, "https://ph.example");
}
