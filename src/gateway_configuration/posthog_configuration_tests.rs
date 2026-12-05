use super::PostHogConfiguration;

#[test]
fn blank_or_missing_token_disables_product_events() {
    assert!(
        PostHogConfiguration::from_values(None, None, false)
            .unwrap()
            .is_none()
    );
    assert!(
        PostHogConfiguration::from_values(Some("  ".into()), None, false)
            .unwrap()
            .is_none()
    );
}

#[test]
fn host_defaults_to_eu_cloud_and_drops_trailing_slash() {
    let defaulted = PostHogConfiguration::from_values(Some("phc_test".into()), None, false)
        .unwrap()
        .unwrap();
    assert_eq!(defaulted.host, "https://eu.i.posthog.com");

    let custom = PostHogConfiguration::from_values(
        Some(" phc_test ".into()),
        Some("https://ph.example/".into()),
        false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(custom.project_token, "phc_test");
    assert_eq!(custom.host, "https://ph.example");
}

fn host_result(host: &str, allow_loopback: bool) -> bool {
    PostHogConfiguration::from_values(Some("phc_test".into()), Some(host.into()), allow_loopback)
        .is_ok()
}

#[test]
fn host_must_be_https_url() {
    assert!(!host_result("not a url", false));
    assert!(!host_result("http://ph.example", false));
    assert!(!host_result("http://ph.example", true));
    assert!(!host_result("ftp://ph.example", true));
}

#[test]
fn loopback_http_host_needs_the_loopback_opt_in() {
    assert!(!host_result("http://127.0.0.1:8000", false));
    assert!(host_result("http://127.0.0.1:8000", true));
    assert!(host_result("http://localhost:8000", true));
}
