use super::discover_authorization_server::DiscoveredEndpoints;
use super::oauth_endpoints::combine;

fn discovered() -> DiscoveredEndpoints {
    DiscoveredEndpoints {
        authorization_endpoint: "https://idp.example/idp-authorize".into(),
        token_endpoint: "https://idp.example/idp-token".into(),
    }
}

#[test]
fn falls_back_to_the_auth0_paths_without_discovery_or_overrides() {
    let endpoints = combine("https://tenant.example/", None, None, None);

    assert_eq!(endpoints.authorize, "https://tenant.example/authorize");
    assert_eq!(endpoints.token, "https://tenant.example/oauth/token");
}

#[test]
fn uses_discovered_endpoints_when_no_override_is_set() {
    let found = discovered();
    let endpoints = combine("https://issuer.example", None, None, Some(&found));

    assert_eq!(endpoints.authorize, "https://idp.example/idp-authorize");
    assert_eq!(endpoints.token, "https://idp.example/idp-token");
}

#[test]
fn each_override_wins_over_discovery_for_its_own_endpoint_only() {
    let found = discovered();
    let endpoints = combine(
        "https://issuer.example",
        Some("https://override.example/authorize"),
        None,
        Some(&found),
    );

    assert_eq!(endpoints.authorize, "https://override.example/authorize");
    assert_eq!(endpoints.token, "https://idp.example/idp-token");
}

#[test]
fn both_overrides_apply_without_discovery() {
    let endpoints = combine(
        "https://issuer.example",
        Some("https://a.example/authorize"),
        Some("https://a.example/token"),
        None,
    );

    assert_eq!(endpoints.authorize, "https://a.example/authorize");
    assert_eq!(endpoints.token, "https://a.example/token");
}
